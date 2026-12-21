// Marks dist/cjs as CommonJS: the package is "type": "module", so Node would read its .js files as
// ES modules otherwise.
import { writeFileSync } from "node:fs";

writeFileSync("dist/cjs/package.json", `${JSON.stringify({ type: "commonjs" }, null, 2)}\n`);
