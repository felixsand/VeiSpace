import 'dart:async';
import 'dart:convert';
// ignore: deprecated_member_use
import 'dart:html' as html;
import 'package:flutter/material.dart';

final token = Uri.base.fragment;
void main() {
  final key = token;
  runApp(
    MaterialApp(
      debugShowCheckedModeBanner: false,
      initialRoute: '/',
      title: 'VeiSpace Notes',
      theme: ThemeData(
        fontFamily: "Roboto",
        colorScheme: ColorScheme.fromSeed(seedColor: const Color(0xff5944be)),
        scaffoldBackgroundColor: const Color(0xfff5f5fa),
        useMaterial3: true,
      ),
      home: Sharing(keyValue: key),
    ),
  );
}

class Sharing extends StatefulWidget {
  const Sharing({super.key, required this.keyValue});
  final String keyValue;
  @override
  State<Sharing> createState() => _Sharing();
}

class _Sharing extends State<Sharing> {
  Map data = {};
  bool busy = false, disconnected = false;
  int choice = 0;
  Timer? timer;
  static const notes = [
    'Meet at the trailhead at 09:00.',
    'Bring a notebook and a pencil.',
    'The ferry leaves at noon.',
  ];
  static const labels = {
    'idle': 'Choose a sample note',
    'routing': 'Starting two peers',
    'sending': 'Sending the invitation',
    'invite': 'Reader invitation received',
    'accepting': 'Verifying acceptance',
    'delivery': 'Delivering the encrypted note',
    'receipt': 'Checking the signed receipt',
    'checking': 'Reopening Bob’s profile',
    'verified': 'Delivery verified',
    'declined': 'Invitation declined',
    'error': 'Exchange stopped',
  };
  @override
  void initState() {
    super.initState();
    request('status');
    timer = Timer.periodic(const Duration(milliseconds: 650), (_) {
      if (!busy) request('status');
    });
  }

  @override
  void dispose() {
    timer?.cancel();
    super.dispose();
  }

  Future<void> request(String action) async {
    if (busy) return;
    busy = true;
    try {
      final r = await html.HttpRequest.request(
        '/session',
        method: 'POST',
        requestHeaders: {
          'X-Preview': widget.keyValue,
          'X-Action': action,
          'X-Generation': '${data['generation'] ?? 0}',
        },
      ).timeout(const Duration(seconds: 45));
      final next = jsonDecode(r.responseText!);
      if (mounted && (disconnected || jsonEncode(data) != jsonEncode(next)))
        setState(() {
          data = next;
          disconnected = false;
        });
    } catch (_) {
      if (mounted) setState(() => disconnected = true);
    } finally {
      busy = false;
    }
  }

  Widget panel(String who, String role, IconData icon, List<Widget> children) =>
      Container(
        padding: const EdgeInsets.all(22),
        decoration: BoxDecoration(
          color: Colors.white,
          border: Border.all(color: const Color(0xffe6e4ef)),
          borderRadius: BorderRadius.circular(20),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Row(
              children: [
                CircleAvatar(
                  backgroundColor: const Color(0xffeeeafa),
                  child: Icon(icon, color: const Color(0xff5643aa)),
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        who,
                        style: const TextStyle(
                          fontSize: 19,
                          fontWeight: FontWeight.w700,
                        ),
                      ),
                      Text(role),
                    ],
                  ),
                ),
              ],
            ),
            const Divider(height: 36),
            ...children,
          ],
        ),
      );
  Widget note(int i) => Container(
    padding: const EdgeInsets.all(16),
    margin: const EdgeInsets.only(bottom: 18),
    decoration: BoxDecoration(
      color: const Color(0xfff4f2ff),
      borderRadius: BorderRadius.circular(12),
    ),
    child: Text(notes[i], style: const TextStyle(fontSize: 18, height: 1.55)),
  );
  @override
  Widget build(BuildContext context) {
    final phase = data['phase'] ?? 'loading',
        idle = phase == 'idle',
        verified = phase == 'verified',
        invite = phase == 'invite',
        local = data['offline'] == true;
    final working = [
      'routing',
      'sending',
      'accepting',
      'delivery',
      'receipt',
      'checking',
    ].contains(phase);
    final a = panel('Alice', 'Sender · Owner', Icons.edit_note_rounded, [
      if (idle) ...[
        for (int i = 0; i < notes.length; i++)
          Padding(
            padding: const EdgeInsets.only(bottom: 8),
            child: OutlinedButton(
              onPressed: () => setState(() => choice = i),
              style: OutlinedButton.styleFrom(
                backgroundColor: choice == i
                    ? const Color(0xffeeeafa)
                    : Colors.white,
                padding: const EdgeInsets.symmetric(
                  horizontal: 14,
                  vertical: 19,
                ),
                shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(12),
                ),
              ),
              child: Row(
                children: [
                  Icon(
                    choice == i
                        ? Icons.radio_button_checked
                        : Icons.radio_button_off,
                  ),
                  const SizedBox(width: 10),
                  Expanded(child: Text(notes[i])),
                ],
              ),
            ),
          ),
        const SizedBox(height: 8),
        FilledButton(
          onPressed: disconnected ? null : () => request('start$choice'),
          child: const Text('Invite Bob'),
        ),
      ] else if (phase != 'loading') ...[
        note(data['sample']),
        Text(
          verified
              ? 'Bob’s signature matches the exact saved note.'
              : phase == 'declined'
              ? 'The note was not sent.'
              : invite
              ? 'Waiting for Bob to respond.'
              : working
              ? 'Waiting for a verified receipt.'
              : 'No verified delivery.',
        ),
      ],
    ]);
    final b = panel('Bob', 'Recipient · Reader', Icons.person_outline_rounded, [
      if (invite) ...[
        const Text(
          'Alice invited you to read a note.',
          style: TextStyle(fontSize: 19, fontWeight: FontWeight.w600),
        ),
        const SizedBox(height: 12),
        const Text('The invitation signature has been verified.'),
        const SizedBox(height: 24),
        Wrap(
          spacing: 10,
          runSpacing: 10,
          children: [
            FilledButton(
              onPressed: disconnected ? null : () => request('accept'),
              child: const Text('Accept'),
            ),
            OutlinedButton(
              onPressed: disconnected ? null : () => request('decline'),
              child: const Text('Decline'),
            ),
          ],
        ),
      ] else if ((idle || phase == 'declined') && data['previous'] != null) ...[
        const Text(
          'Last received note',
          style: TextStyle(fontSize: 16, fontWeight: FontWeight.w700),
        ),
        const SizedBox(height: 10),
        note(data['previous']),
        const Text(
          'Signature checked and note restored from Bob’s test profile.',
        ),
      ] else if (data['restored'] != null) ...[
        note(data['restored']),
        Text(
          verified
              ? 'Reopened and verified in a fresh process.'
              : 'Saved in Bob’s test profile.',
        ),
      ] else ...[
        const SizedBox(height: 16),
        const Icon(
          Icons.lock_outline_rounded,
          size: 38,
          color: Color(0xff817a9d),
        ),
        const SizedBox(height: 16),
        Text(
          phase == 'declined'
              ? 'No access granted.'
              : idle
              ? 'The invitation will appear here.'
              : working
              ? 'Waiting for the exchange to complete.'
              : 'No note received.',
          textAlign: TextAlign.center,
        ),
        const SizedBox(height: 15),
      ],
    ]);
    return Scaffold(
      body: SafeArea(
        child: SingleChildScrollView(
          padding: const EdgeInsets.all(20),
          child: Center(
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 920),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  const SizedBox(height: 18),
                  const Row(
                    children: [
                      Icon(Icons.layers_rounded, color: Color(0xff5944be)),
                      SizedBox(width: 8),
                      Text(
                        'VeiSpace Notes',
                        style: TextStyle(
                          fontSize: 19,
                          fontWeight: FontWeight.w700,
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 28),
                  Text(
                    local
                        ? 'OFFLINE TEST  /  SIMULATED DELIVERY'
                        : 'SHARING PREVIEW  /  SAVED PROFILES',
                    style: const TextStyle(
                      fontSize: 12,
                      letterSpacing: 1.25,
                      fontWeight: FontWeight.w700,
                      color: Color(0xff655297),
                    ),
                  ),
                  const SizedBox(height: 10),
                  Text(
                    disconnected
                        ? 'Connection lost'
                        : labels[phase] ?? 'Opening preview…',
                    style: TextStyle(
                      color: verified
                          ? const Color(0xff116750)
                          : const Color(0xff252039),
                      fontSize: 30,
                      fontWeight: FontWeight.bold,
                    ),
                  ),
                  const SizedBox(height: 10),
                  Text(
                    disconnected
                        ? 'Keep the launcher running and open the link in Terminal.'
                        : phase == 'error'
                        ? data['detail']
                        : local
                        ? 'Local test only. No public network traffic.'
                        : 'Both peers run on this Mac. Only sample notes are used. Contact cards are exchanged automatically.',
                  ),
                  const SizedBox(height: 22),
                  if (working) const LinearProgressIndicator(),
                  const SizedBox(height: 10),
                  LayoutBuilder(
                    builder: (_, c) => c.maxWidth < 680
                        ? Column(
                            crossAxisAlignment: CrossAxisAlignment.stretch,
                            children: [a, const SizedBox(height: 16), b],
                          )
                        : Row(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Expanded(child: a),
                              const SizedBox(width: 20),
                              Expanded(child: b),
                            ],
                          ),
                  ),
                  const SizedBox(height: 18),
                  if (!idle && phase != 'loading')
                    Align(
                      alignment: Alignment.centerLeft,
                      child: OutlinedButton(
                        onPressed: disconnected ? null : () => request('reset'),
                        child: Text(
                          working || invite
                              ? 'Cancel exchange'
                              : 'New exchange',
                        ),
                      ),
                    ),
                  const SizedBox(height: 16),
                  const Text(
                    'Test identities and Bob’s last received sample stay on this Mac. The next accepted note replaces that sample. Your personal notes are separate.',
                    style: TextStyle(color: Color(0xff676275), height: 1.5),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
