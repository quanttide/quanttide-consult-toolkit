const UUID_PATTERN =
  /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

/** UUID 形状：8-4-4-4-12 位十六进制。校验与定位共享这一份规则。 */
export function isUuid(value: string): boolean {
  return UUID_PATTERN.test(value);
}
