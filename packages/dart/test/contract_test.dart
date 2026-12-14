import 'dart:io';

import 'package:quanttide_consult/quanttide_consult.dart';
import 'package:test/test.dart';

// dart test 的工作目录是包根（packages/dart），契约在工具箱根下
String _expectedDomain() {
  final script = File('../../scripts/contract.sh').readAsStringSync();
  for (final line in script.split('\n')) {
    if (line.startsWith('contract_domain=')) {
      return line
          .substring('contract_domain='.length)
          .trim()
          .replaceAll('"', '');
    }
  }
  throw StateError('contract.sh 应声明 contract_domain');
}

void main() {
  test('领域名与 contract.sh 一致', () {
    expect(domain, _expectedDomain());
  });
}
