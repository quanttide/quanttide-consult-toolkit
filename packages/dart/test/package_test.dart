import 'package:quanttide_consult/quanttide_consult.dart';
import 'package:test/test.dart';

void main() {
  test('领域英文名', () {
    expect(domain, 'consulting-management');
  });

  test('包版本与 pubspec 一致', () {
    expect(version, '0.1.0-alpha.2');
  });
}
