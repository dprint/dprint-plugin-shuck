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

// shuck's parser allows 100 levels of nesting, and command substitutions need more stack
// for that than the 1 MiB Rust gives a Wasm module, so a stack that's too small fails here
const nested = (depth) => "echo " + "$(".repeat(depth) + "echo" + ")".repeat(depth) + "\n";
assert.strictEqual(formatter.formatText({ filePath: "file.sh", fileText: nested(100) }), nested(100));
assert.throws(() => formatter.formatText({ filePath: "file.sh", fileText: nested(101) }), /AST nesting too deep/);
