import 'dart:js_interop';
import 'smoke.dart';

@JS('window.reportSmoke')
external void reportSmoke(JSString status);

Future<void> main() async {
  try {
    await smoke(Uri.base.queryParameters['phase']!);
    reportSmoke('passed'.toJS);
  } catch (e) {
    reportSmoke('failed: ${e.runtimeType}'.toJS);
    rethrow;
  }
}
