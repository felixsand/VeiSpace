"""Loopback-only UI for two disposable native Veilid peers. No credentials in logs."""
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import fcntl, json, os, secrets, subprocess, sys, tempfile, threading, webbrowser
from pathlib import Path


binary, mode = sys.argv[1:]
if mode not in ('live', '--offline'):
    sys.exit('Use live or --offline')
root = Path(__file__).resolve().parent / 'build' / 'web'
local = mode == '--offline'
os.umask(0o077)
profile=Path.home() / "Library" / "Application Support" / "VeiSpace-Preview-Restart-v1" / ("offline" if local else "live")
profile.mkdir(mode=0o700,parents=True,exist_ok=True)
guard=(profile/"preview.lock").open("a")
try: fcntl.flock(guard,fcntl.LOCK_EX|fcntl.LOCK_NB)
except BlockingIOError: sys.exit("This preview is already open. Stop it with Ctrl+C before restarting.")

def inspect(role):
    result=subprocess.run([binary,str(profile),role,'inspect','0',str(profile)],stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True,timeout=35)
    if result.returncode: raise RuntimeError("Cannot verify the test profile. Saved data was retained.")
    line=result.stdout.strip()
    if line=='EMPTY': return None
    if line in ('LAST 0','LAST 1','LAST 2'): return int(line[-1])
    raise RuntimeError('Unexpected profile status')
inspect('A')
previous=inspect('B')
token = secrets.token_urlsafe(32)
lock = threading.RLock()
state = dict(previous=previous,phase='idle', sample=0, restored=None, offline=local, detail='', generation=0)
peers, cards = {}, {}
folder = None
def stop():
    global folder
    for p in peers.values():
        if p.poll() is None: p.terminate()
    for p in peers.values():
        try: p.wait(timeout=3)
        except subprocess.TimeoutExpired:
            p.kill()
            p.wait()
        p.stdin.close()
    peers.clear()
    cards.clear()
    if folder:
        folder.cleanup()
        folder = None

def fail(reason):
    state.update(phase='error', detail=reason)
    stop()

def write(role, value):
    peers[role].stdin.write(value+'\n')
    peers[role].stdin.flush()

def observe(role, p):
    error = 'Peer '+role+' stopped before completing the exchange.'
    try:
        for raw in p.stdout:
            line = raw.strip()
            with lock:
                if peers.get(role) is not p: return
                if line.startswith('VS1|'+role+'|'):
                    cards[role] = line
                    if len(cards)==2:
                        state['phase']='sending'
                        write('A',cards['B'])
                        write('B',cards['A'])
                        cards.clear()
                elif line.startswith('Verified reader invitation') and role=='B':
                    state['phase']='invite'
                elif line.startswith('3/4 A') and state['phase']=='accepting':
                    state['phase']='delivery'
                elif line.startswith('SAMPLE ') and role=='B':
                    value=int(line.split()[1])
                    if value!=state['sample']:
                        fail('Restored note did not match the selection.')
                        return
                    state.update(phase='receipt',restored=value)
                elif line.startswith('A: verified signed receipt'):
                    state['verified']=True
                elif line.startswith('Error: "'):
                    message=line.split('"')[1]
                    if message.replace(' ','').isalnum() and len(message)<65:
                        error='Peer '+role+' · '+message
        code=p.wait()
        with lock:
            if peers.get(role) is not p: return
            if code: fail(error)
            else:
                state['done']+=1
                if state['done']==2:
                    if state.get('verified') and state['restored']==state['sample']:
                        stop()
                        state.update(phase='checking')
                        try:
                            saved=inspect('B')
                            if saved!=state['sample']: raise RuntimeError()
                            state.update(phase='verified',previous=saved)
                        except (RuntimeError,subprocess.TimeoutExpired,OSError):
                            fail('The receipt passed but the saved note could not be verified after restarting Bob.')
                    else: fail('Missing receipt or restored note.')
    except (OSError,ValueError,KeyError):
        with lock:
            if peers.get(role) is p: fail(error)
    finally:
        p.stdout.close()

def start(sample):
    global folder
    folder=tempfile.TemporaryDirectory()
    state.update(phase='routing',sample=sample,restored=None,verified=False,done=0,detail='')
    for role in 'AB':
        p=subprocess.Popen([binary,folder.name,role,'--test-cards' if local else ('send' if role=='A' else 'receive'),str(sample if role=='A' else 0),str(profile)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,bufsize=1)
        peers[role]=p
        threading.Thread(target=observe,args=(role,p),daemon=True).start()

def act(action):
    if action=='status': return
    phase=state['phase']
    if action=='reset':
        stop()
        try: state.update(phase='idle',restored=None,detail='',previous=inspect('B'))
        except (RuntimeError,subprocess.TimeoutExpired,OSError): fail('Saved note check failed.')
    elif action in ('start0','start1','start2') and phase=='idle': start(int(action[-1]))
    elif action=='accept' and phase=='invite':
        state.update(phase='accepting')
        write('B','ACCEPT')
    elif action=='decline' and phase=='invite':
        write('B','DECLINE')
        state.update(phase='declined')
        stop()
    else: return
    state['generation']+=1

class Handler(SimpleHTTPRequestHandler):
    def __init__(self,*args,**kwargs): super().__init__(*args,directory=str(root),**kwargs)
    def log_message(self,*args): pass
    def end_headers(self):
        self.send_header('Cache-Control','no-store')
        self.send_header('Referrer-Policy','no-referrer')
        self.send_header('X-Frame-Options','DENY')
        self.send_header('Cross-Origin-Resource-Policy','same-origin')
        super().end_headers()
    def list_directory(self,path): return self.send_error(404)
    def do_GET(self):
        if self.headers.get('Host')!=host: return self.send_error(403)
        super().do_GET()
    def do_POST(self):
        if (self.headers.get('Host')!=host or self.headers.get('Origin')!=origin or
            self.headers.get('X-Preview')!=token or self.path!='/session'):
            return self.send_error(403)
        with lock:
            try:
                if self.headers.get('X-Generation')==str(state['generation']):
                    act(self.headers.get('X-Action'))
            except OSError: fail('Could not communicate with the native peer.')
            data=json.dumps(state).encode()
        self.send_response(200)
        self.send_header('Content-Type','application/json')
        self.send_header('Content-Length',str(len(data)))
        self.end_headers()
        self.wfile.write(data)

server=ThreadingHTTPServer(('127.0.0.1',0),Handler)
host='127.0.0.1:'+str(server.server_port)
origin='http://'+host
url=origin+'/#'+token
print('Open this private preview on this Mac only. Stop with Ctrl+C.\n'+url,flush=True)
try:
    if not os.environ.get('PREVIEW_HEADLESS'): webbrowser.open(url)
    server.serve_forever()
except KeyboardInterrupt: pass
finally:
    server.server_close()
    with lock: stop()
