import 'package:flutter/material.dart';
import 'package:veispace_sdk/veispace.dart' as engine;

void main() => runApp(const MaterialApp(home: NotePage()));

class NotePage extends StatefulWidget {
  const NotePage({super.key});
  @override
  State<NotePage> createState() => _NotePageState();
}

class _NotePageState extends State<NotePage> {
  final text = TextEditingController();
  bool busy = true;
  bool ready = false;
  bool exists = false;
  String status = 'Opening local storage…';

  @override
  void initState() {
    super.initState();
    open();
  }

  Future<void> open() async {
    await perform(() async {
      await engine.RustLib.init();
      if (!await engine.tryInitialize()) {
        status =
            'This note is open in another session. Close it and reopen here.';
        return;
      }
      final note = await engine.readNote();
      if (!mounted) return;
      text.text = note ?? '';
      exists = note != null;
      ready = true;
      status = exists ? 'Document restored' : 'No saved document';
    });
  }

  Future<void> perform(Future<void> Function() action) async {
    setState(() => busy = true);
    try {
      await action();
    } catch (_) {
      status = ready
          ? 'Write failed. Your draft is still here.'
          : 'Could not open local storage. Check storage access and restart.';
    } finally {
      if (mounted) setState(() => busy = false);
    }
  }

  @override
  void dispose() {
    text.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: const Text('VeiSpace Notes')),
    body: Padding(
      padding: const EdgeInsets.all(24),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(status),
          if (exists)
            TextField(
              controller: text,
              enabled: !busy,
              maxLines: 5,
              decoration: const InputDecoration(labelText: 'Document contents'),
            ),
          FilledButton(
            onPressed: busy || !ready
                ? null
                : () => perform(() async {
                    if (exists) {
                      await engine.saveNote(text: text.text);
                      status = 'Saved locally';
                    } else {
                      await engine.createNote();
                      exists = true;
                      status = 'Document created';
                    }
                  }),
            child: Text(exists ? 'Save' : 'Create document'),
          ),
        ],
      ),
    ),
  );
}
