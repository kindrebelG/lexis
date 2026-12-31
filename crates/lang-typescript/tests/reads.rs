use lexis_lang_typescript::TypeScript;
use lexis_tree::{outline, Files, Language};
use std::collections::BTreeMap;

const ORDERS: &str = r#"
import db, { type Row as DbRow } from "./db";
import * as money from "@shop/money";
export * from "./types";

export interface Store { save(order: Order): Promise<void> }

export class Orders extends Base implements Store {
  private rows: DbRow[] = [];
  constructor(private readonly store: Store) { super(); }
  async place(order: Order): Promise<Receipt> {
    if (!order.lines.length) throw new EmptyOrder(order.id);
    for (const line of order.lines) this.total += money.price(line);
    await this.store.save(order);
    return receiptFor(order);
  }
}

export const receiptFor = (order: Order) => ({ id: order.id });
export default Orders;
"#;

#[test]
fn a_file_becomes_a_neutral_tree() {
    let unit = TypeScript.read("orders.ts", ORDERS).unwrap();
    assert!(!unit.partial);
    assert_eq!(outline(&unit).trim(), r#"
use default, Row from ./db
use * from @shop/money
pass on * from ./types
open contract Store
  open function save: Promise
    takes order: Order
open type Orders
  is a Base
  is a Store
  field rows: DbRow
  open function constructor
    open takes store: Store
    call super
  open function place: Promise Receipt
    takes order: Order
    if
      fail
        make EmptyOrder
    each
      change this.total
        call money.price
    wait
      call this.store.save
    return
      call receiptFor
open function receiptFor
  takes order: Order
"#.trim());
    assert_eq!(unit.name(unit.main.unwrap()), "Orders");
}

struct Memory(BTreeMap<&'static str, &'static str>);

impl Files for Memory {
    fn has(&self, path: &str) -> bool {
        self.0.contains_key(path)
    }
    fn read(&self, path: &str) -> Option<String> {
        self.0.get(path).map(|s| s.to_string())
    }
    fn named(&self, file: &str) -> Vec<String> {
        self.0.keys().filter(|p| p.rsplit('/').next() == Some(file)).map(|p| p.to_string()).collect()
    }
    fn inside(&self, dir: &str) -> Vec<String> {
        self.0.keys().filter(|p| p.rsplit_once('/').map_or("", |(d, _)| d) == dir).map(|p| p.to_string()).collect()
    }
}

#[test]
fn modules_are_found_the_way_the_compiler_finds_them() {
    let files = Memory(BTreeMap::from([
        ("app/tsconfig.json", "{ // aliases\n \"compilerOptions\": { \"baseUrl\": \".\", \"paths\": { \"@/*\": [\"src/*\"], }, } }"),
        ("app/src/a.ts", ""),
        ("app/src/b/index.tsx", ""),
        ("packages/money/package.json", r#"{ "name": "@shop/money", "main": "dist/index.js" }"#),
        ("packages/money/src/index.ts", ""),
        ("packages/money/src/round.ts", ""),
    ]));
    let r = TypeScript.resolver(&files);
    let from = "app/src/a.ts";
    assert_eq!(r.files("./b", from), ["app/src/b/index.tsx"]);
    assert_eq!(r.files("./a.js", from), ["app/src/a.ts"]);
    assert_eq!(r.files("@/b", from), ["app/src/b/index.tsx"]);
    assert_eq!(r.files("@shop/money", from), ["packages/money/src/index.ts"]);
    assert_eq!(r.files("@shop/money/round", from), ["packages/money/src/round.ts"]);
    assert!(r.files("react", from).is_empty());
}

#[test]
fn aliases_are_found_wherever_a_package_keeps_them() {
    let files = Memory(BTreeMap::from([
        ("package.json", r##"{ "name": "shop", "imports": { "#types/*": "./types/*.d.ts" } }"##),
        ("tsconfig.oss.json", r##"{ "compilerOptions": { "paths": { "@server/*": ["./server/*"], "#dynamic/*": ["./server/*"] } } }"##),
        ("tsconfig.saas.json", r##"{ "compilerOptions": { "paths": { "@server/*": ["./server/*"], "#dynamic/*": ["./private/*"] } } }"##),
        ("server/db.ts", ""),
        ("private/pay.ts", ""),
        ("types/hot.d.ts", ""),
        ("web/tsconfig.json", r##"{ "compilerOptions": { "paths": { "@/*": ["./src/*"] } } }"##),
        ("web/src/icons.ts", ""),
        ("channels/a.ts", ""),
        ("channels/package.json", r##"{ "name": "channels", "dependencies": { "storefront": "workspace:@acme/shop-app@*" } }"##),
        ("app/package.json", r##"{ "name": "@acme/shop-app" }"##),
        ("app/views/cart.tsx", ""),
    ]));
    let r = TypeScript.resolver(&files);
    let from = "server/db.ts";
    assert_eq!(r.files("@server/db", from), ["server/db.ts"]);
    assert_eq!(r.files("#dynamic/pay", from), ["private/pay.ts"]);
    assert_eq!(r.files("#types/hot", from), ["types/hot.d.ts"]);
    assert_eq!(r.files("storefront/views/cart", "channels/a.ts"), ["app/views/cart.tsx"]);
    // Built by `web`, though it lies beside it.
    assert_eq!(r.files("@/icons", "channels/a.ts"), ["web/src/icons.ts"]);
}

#[test]
fn what_is_handed_on_is_dealt_with_too() {
    let outside = |source: &str| TypeScript.outside().used_by(&TypeScript.read("a.ts", source).unwrap()).into_iter().collect::<Vec<_>>();
    assert_eq!(outside("export function open(factory: IDBFactory = indexedDB) { return factory.open('x'); }"), ["indexedDB"]);
    assert_eq!(outside("export const send = async (get = fetch) => (await get('/x')).json();"), ["fetch"]);
    assert_eq!(outside("export const client = make({ fetch });"), ["fetch"]);
    // Its own, a member, a type and a key are not.
    assert!(outside("export const make = (fetch: () => void) => ({ run: fetch });").is_empty());
    assert!(outside("import { fetch } from './mine';\nexport const client = make(fetch);").is_empty());
    assert!(outside("export const a = (x: Api) => x.fetch;").is_empty());
    assert!(outside("export type Get = typeof fetch;").is_empty());
    assert!(outside("export const a = { fetch: 1, 'indexedDB': 2 };").is_empty());
}

#[test]
fn the_page_around_a_program_is_told_apart() {
    let outside = |source: &str| TypeScript.outside().used_by(&TypeScript.read("a.ts", source).unwrap()).into_iter().collect::<Vec<_>>();
    assert_eq!(outside("export const mark = () => document.createElement('i');"), ["browser document"]);
    assert_eq!(outside("export const mix = () => new OfflineAudioContext(2, 48000, 48000);"), ["browser OfflineAudioContext"]);
    assert_eq!(outside("export const later = (f: () => void) => requestAnimationFrame(f);"), ["browser requestAnimationFrame"]);
    assert_eq!(outside("export const save = () => localStorage.setItem('a', '1');"), ["localStorage"]);
    // To ask whether there is a page is not to use it, and a project may have documents of its own.
    assert!(outside("export const served = typeof window === 'undefined';").is_empty());
    assert!(outside("export const title = (document: { title: string }) => document.title;").is_empty());
    assert!(outside("export function make() { const [document, setDocument] = signal(); return () => document()?.title ?? document.title; }").is_empty());
    assert!(outside("import { document } from './mine';\nexport const title = () => document.title;").is_empty());
}
