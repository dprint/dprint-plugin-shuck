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
assert.throws(
  () => formatter.formatText({ filePath: "file.sh", fileText: "echo $(\n" }),
  (err) => err.message.split("parse error").length === 2,
);

// shuck reports an error for nesting that uses too much stack, but it allows more stack than
// the 1 MiB Rust gives a Wasm module, so a stack that's too small traps here instead
const nested = (depth) => "echo " + "$(".repeat(depth) + "echo" + ")".repeat(depth) + "\n";
assert.strictEqual(formatter.formatText({ filePath: "file.sh", fileText: nested(100) }), nested(100));
const nestedIfs = "echo " + "$(if true; then echo ".repeat(1000) + "x" + "; fi)".repeat(1000) + "\n";
assert.throws(
  () => formatter.formatText({ filePath: "file.sh", fileText: nestedIfs }),
  (err) => !(err instanceof WebAssembly.RuntimeError),
);
