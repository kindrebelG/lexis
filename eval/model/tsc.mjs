// What the TypeScript compiler says every name in a repository stands for:
// `user file, name, defining file, defined name`, parted by tabs. Reads only.
//   node tsc.mjs REPO > truth.tsv      (typescript is found through TS_DIR)
import { createRequire } from "node:module";
import fs from "node:fs";
import path from "node:path";
const ts = createRequire(process.env.TS_DIR + "/")("typescript");
const root = fs.realpathSync(process.argv[2]);
const configs = [];
(function look(dir) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    if (e.isDirectory() && !["node_modules", ".git", "dist", "build"].includes(e.name)) look(path.join(dir, e.name));
    else if (e.isFile() && /^tsconfig(\.app)?\.json$/.test(e.name)) configs.push(path.join(dir, e.name));
  }
})(root);
const out = new Set(), done = new Set();
const S = ts.SyntaxKind;
for (const c of configs.sort((a, b) => b.length - a.length)) {
  let parsed;
  try {
    parsed = ts.getParsedCommandLineOfConfigFile(c, { noEmit: true, skipLibCheck: true, allowJs: true, types: [] }, { ...ts.sys, onUnRecoverableConfigFileDiagnostic() {} });
  } catch { continue }
  const wanted = (parsed?.fileNames ?? []).filter(f => !done.has(f) && !f.includes("/node_modules/"));
  if (!wanted.length) continue;
  const program = ts.createProgram(wanted, parsed.options), checker = program.getTypeChecker();
  for (const f of wanted) {
    const file = program.getSourceFile(f);
    if (!file || done.has(f)) continue;
    done.add(f);
    const from = path.relative(root, f);
    const visit = n => {
      if ((ts.isIdentifier(n) || ts.isPrivateIdentifier(n)) && isMention(n)) {
        let s;
        try { s = checker.getSymbolAtLocation(n); if (s && s.flags & ts.SymbolFlags.Alias) s = checker.getAliasedSymbol(s); } catch {}
        for (const d of s?.declarations ?? []) {
          if (isInner(d)) continue;
          const to = d.getSourceFile().fileName;
          if (!to.startsWith(root + "/") || to.includes("/node_modules/")) continue;
          out.add([from, n.text, path.relative(root, to), ts.isSourceFile(d) ? "*" : d.name?.text ?? "default"].join("\t"));
        }
      }
      ts.forEachChild(n, visit);
    };
    visit(file);
  }
}
function isMention(n) {
  const p = n.parent;
  if (p.name === n && !ts.isPropertyAccessExpression(p) && !ts.isJsxAttribute(p)) return ts.isShorthandPropertyAssignment(p) && false;
  if (p.propertyName === n || p.label === n) return false;
  return ![S.ImportSpecifier, S.ExportSpecifier, S.ImportClause, S.NamespaceImport, S.JsxAttribute, S.JsxClosingElement, S.ExportAssignment].includes(p.kind);
}
// Parameters, locals and members of types without a name are nobody's concern.
function isInner(d) {
  if ([S.Parameter, S.TypeParameter, S.BindingElement, S.PropertyAssignment, S.ShorthandPropertyAssignment, S.TypeLiteral, S.ObjectLiteralExpression].includes(d.kind)) return true;
  if (d.kind === S.MethodDeclaration && d.parent.kind === S.ObjectLiteralExpression) return true;
  for (let p = d.parent; p; p = p.parent) if (ts.isFunctionLike(p)) return true;
  return false;
}
process.stdout.write([...out].sort().join("\n") + "\n");
process.stderr.write(`${configs.length} configs, ${done.size} files, ${out.size} uses\n`);
fs.writeFileSync(process.argv[3], [...done].map(f => path.relative(root, f)).join("\n"));
