import 'package:veispace_sdk/veispace.dart' as engine;

/// Two invocations must use the same persistent profile and distinct VMs/pages.
Future<void> smoke(String phase) async {
  await engine.RustLib.init();
  if (await engine.engineVersion() != '0.3.0') throw StateError('version');
  if (phase == 'version') {
    engine.RustLib.dispose();
    return;
  }
  await engine.initialize();
  const expected = 'Saved across restart 🌲';
  switch (phase) {
    case 'write':
      if (await engine.readNote() != null) throw StateError('fixture exists');
      await engine.createNote();
      await engine.saveNote(text: expected);
    case 'read':
      if (await engine.readNote() != expected) throw StateError('restore');
    default:
      throw ArgumentError.value(phase);
  }
  await engine.shutdown();
  engine.RustLib.dispose();
}
