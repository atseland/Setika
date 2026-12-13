// Filvelgeren i webappen (ui/src/web/files.ts) mot kontrakten fra motoren.
import assert from "node:assert/strict";
import { describe, it } from "vitest";
import { FILE_READS } from "../src/generated/contract.ts";
import { ACCEPT } from "../src/web/files.ts";

describe("webappens filvelger", () => {
  it("har filtyper for nøyaktig de filkommandoene som leser en valgt fil", () => {
    assert.deepEqual(Object.keys(ACCEPT).sort(), [...FILE_READS].sort());
  });
});
