// @ts-check
const assert = require("assert");
const createFromBuffer = require("@dprint/formatter").createFromBuffer;
const getBuffer = require("./index").getBuffer;

const formatter = createFromBuffer(getBuffer());
const result = formatter.formatText({
  filePath: "file.sh",
  fileText: "echo   hello\n",
});

assert.strictEqual(result, "echo hello\n");

// shuck-formatter can't parse Bats' `@test` blocks, so `.bats` files aren't matched
assert.ok(!formatter.getFileMatchingInfo().fileExtensions.includes("bats"));

// the parse error is written once, not again as the error's source
assert.throws(() => formatter.formatText({ filePath: "file.sh", fileText: "echo $(\n" }), {
  message: "Formatting failed: parse error at line 1, column 6: syntax error: unterminated command substitution",
});
