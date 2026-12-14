import { readFileSync } from "node:fs";

import { describe, expect, it } from "vitest";

import { DOMAIN } from "../src/index.js";

const script = readFileSync(
  new URL("../../../scripts/contract.sh", import.meta.url),
  "utf-8",
);
const contractLine = script
  .split("\n")
  .find((line) => line.startsWith("contract_domain="));
if (!contractLine) throw new Error("contract.sh 应声明 contract_domain");
const expected = contractLine
  .slice("contract_domain=".length)
  .trim()
  .replace(/^"|"$/g, "");

describe("领域名契约", () => {
  it("领域名与 contract.sh 一致", () => {
    expect(DOMAIN).toBe(expected);
  });
});
