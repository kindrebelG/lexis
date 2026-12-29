//! Writes the page for a made-up shop: `cargo run -p lexis-explorer --example sample -- FILE.html [big]`.
//! The same arguments always give the same page.

use serde_json::{Value, json};

/// A small repeatable random source.
struct Dice(u64);
impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % sides.max(1) as u64) as usize
    }
}

#[derive(Default)]
struct Tree {
    nodes: Vec<Value>,
}
impl Tree {
    fn add(&mut self, parent: i64, kind: &str, name: &str, lines: usize, open: bool) -> usize {
        let language = (kind != "module").then_some("typescript");
        self.nodes.push(
            json!({ "parent": parent, "kind": kind, "name": name, "line": 1,
            "lines": lines, "open": open, "language": language }),
        );
        self.nodes.len() - 1
    }
    fn find(&self, path: &str) -> usize {
        let mut at = 0;
        for part in path.split('/') {
            at = (0..self.nodes.len())
                .find(|&i| self.nodes[i]["parent"] == json!(at) && self.nodes[i]["name"] == part)
                .unwrap_or_else(|| panic!("no {path}"));
        }
        at
    }
}

/// module, file, and its definitions as `kind:name:lines`.
const SHOP: &[(&str, &str, &str)] = &[
    (
        "catalog",
        "product.ts",
        "type:Product:42 type:Variant:24 choice:Availability:8 function:isSellable:14 function:priceOf:22",
    ),
    (
        "catalog",
        "search.ts",
        "contract:ProductIndex:18 function:search:64 function:rankResults:48 constant:PAGE_SIZE:1",
    ),
    (
        "catalog",
        "stock.ts",
        "type:StockLevel:12 function:reserveStock:52 function:releaseStock:28 function:restock:20",
    ),
    (
        "cart",
        "cart.ts",
        "type:Cart:34 type:CartLine:16 function:addLine:38 function:removeLine:20 function:cartTotal:44 function:mergeCarts:30",
    ),
    (
        "cart",
        "discount.ts",
        "choice:Discount:14 function:applyDiscount:72 function:bestDiscount:36 constant:MAX_PERCENT:1",
    ),
    (
        "checkout",
        "checkout.ts",
        "type:Checkout:28 choice:CheckoutStep:10 function:startCheckout:46 function:placeOrder:118 function:validateAddress:54",
    ),
    (
        "checkout",
        "tax.ts",
        "type:TaxRate:8 function:taxFor:60 function:roundTax:12 constant:DEFAULT_RATE:1",
    ),
    (
        "checkout",
        "shipping.ts",
        "contract:Carrier:12 function:quoteShipping:58 function:shippingOptions:34 type:Parcel:14",
    ),
    (
        "orders",
        "order.ts",
        "type:Order:46 type:OrderLine:18 choice:OrderStatus:12 function:orderTotal:40 function:cancelOrder:52",
    ),
    (
        "orders",
        "fulfilment.ts",
        "function:pickAndPack:70 function:shipOrder:48 function:trackParcel:26",
    ),
    (
        "orders",
        "refund.ts",
        "type:Refund:16 function:refundOrder:66 function:refundTotal:30",
    ),
    (
        "payments",
        "gateway.ts",
        "contract:PaymentGateway:22 type:Charge:18 function:charge:56 function:capture:34 function:voidCharge:20",
    ),
    (
        "payments",
        "stripe.ts",
        "type:StripeGateway:140 function:toStripeAmount:12 function:readWebhook:62",
    ),
    (
        "payments",
        "money.ts",
        "type:Money:14 alias:Currency:2 function:addMoney:10 function:formatMoney:24",
    ),
    (
        "customers",
        "customer.ts",
        "type:Customer:30 type:Address:18 function:findCustomer:24 function:saveAddress:28",
    ),
    (
        "customers",
        "loyalty.ts",
        "type:Points:6 function:earnPoints:30 function:redeemPoints:44",
    ),
    (
        "web",
        "routes.ts",
        "function:registerRoutes:96 function:checkoutRoute:64 function:cartRoute:38 function:orderRoute:42",
    ),
    (
        "web",
        "session.ts",
        "type:Session:14 function:readSession:30 function:writeSession:22",
    ),
    (
        "web",
        "emails.ts",
        "function:orderEmail:74 function:refundEmail:40 function:sendEmail:26",
    ),
    (
        "db",
        "client.ts",
        "type:Database:36 function:query:28 function:transaction:44",
    ),
    (
        "db",
        "orders_repo.ts",
        "function:insertOrder:48 function:loadOrder:36 function:updateStatus:22",
    ),
    (
        "db",
        "carts_repo.ts",
        "function:loadCart:30 function:saveCart:34",
    ),
];

/// who uses what, and how often.
const USES: &str = "
web/routes.ts/checkoutRoute>checkout/checkout.ts/placeOrder:3
web/routes.ts/checkoutRoute>checkout/checkout.ts/startCheckout:2
web/routes.ts/checkoutRoute>web/session.ts/readSession:2
web/routes.ts/cartRoute>cart/cart.ts/addLine:2
web/routes.ts/cartRoute>cart/cart.ts/removeLine:1
web/routes.ts/cartRoute>db/carts_repo.ts/saveCart:2
web/routes.ts/orderRoute>db/orders_repo.ts/loadOrder:2
web/routes.ts/orderRoute>orders/refund.ts/refundOrder:1
web/routes.ts/registerRoutes>web/routes.ts/checkoutRoute:1
checkout/checkout.ts/placeOrder>cart/cart.ts/cartTotal:4
checkout/checkout.ts/placeOrder>checkout/tax.ts/taxFor:3
checkout/checkout.ts/placeOrder>checkout/shipping.ts/quoteShipping:2
checkout/checkout.ts/placeOrder>payments/gateway.ts/charge:2
checkout/checkout.ts/placeOrder>catalog/stock.ts/reserveStock:3
checkout/checkout.ts/placeOrder>db/orders_repo.ts/insertOrder:2
checkout/checkout.ts/placeOrder>web/emails.ts/orderEmail:1
checkout/checkout.ts/placeOrder>orders/order.ts/Order:3
checkout/checkout.ts/startCheckout>db/carts_repo.ts/loadCart:1
cart/cart.ts/cartTotal>cart/discount.ts/applyDiscount:3
cart/cart.ts/cartTotal>catalog/product.ts/priceOf:4
cart/cart.ts/addLine>catalog/product.ts/isSellable:2
cart/cart.ts/addLine>catalog/product.ts/Product:3
cart/cart.ts/cartTotal>payments/money.ts/addMoney:5
cart/discount.ts/applyDiscount>payments/money.ts/Money:4
cart/discount.ts/applyDiscount>customers/loyalty.ts/redeemPoints:1
checkout/tax.ts/taxFor>payments/money.ts/Money:3
orders/order.ts/orderTotal>checkout/tax.ts/taxFor:2
orders/order.ts/orderTotal>cart/discount.ts/applyDiscount:2
orders/order.ts/orderTotal>payments/money.ts/addMoney:3
orders/order.ts/cancelOrder>catalog/stock.ts/releaseStock:2
orders/order.ts/cancelOrder>orders/refund.ts/refundOrder:1
orders/refund.ts/refundOrder>payments/stripe.ts/toStripeAmount:2
orders/refund.ts/refundOrder>payments/gateway.ts/voidCharge:1
orders/refund.ts/refundOrder>web/emails.ts/refundEmail:1
orders/refund.ts/refundTotal>checkout/tax.ts/roundTax:2
orders/fulfilment.ts/shipOrder>checkout/shipping.ts/Carrier:2
orders/fulfilment.ts/shipOrder>db/orders_repo.ts/updateStatus:2
payments/stripe.ts/StripeGateway>payments/gateway.ts/PaymentGateway:1
payments/stripe.ts/StripeGateway>payments/money.ts/Money:5
payments/stripe.ts/readWebhook>db/orders_repo.ts/updateStatus:2
payments/gateway.ts/charge>payments/stripe.ts/StripeGateway:2
web/emails.ts/orderEmail>orders/order.ts/orderTotal:1
web/emails.ts/orderEmail>payments/money.ts/formatMoney:4
web/emails.ts/refundEmail>payments/money.ts/formatMoney:2
db/orders_repo.ts/insertOrder>db/client.ts/transaction:3
db/orders_repo.ts/loadOrder>db/client.ts/query:2
db/carts_repo.ts/saveCart>db/client.ts/query:2
db/carts_repo.ts/loadCart>db/client.ts/query:2
catalog/stock.ts/reserveStock>db/client.ts/transaction:2
catalog/search.ts/search>catalog/product.ts/Product:4
customers/loyalty.ts/earnPoints>orders/order.ts/Order:1
";

fn shop(tree: &mut Tree) -> (Vec<Value>, Vec<Value>, Vec<Value>) {
    for &(module, file, items) in SHOP {
        let found = (1..tree.nodes.len())
            .find(|&i| tree.nodes[i]["parent"] == json!(0) && tree.nodes[i]["name"] == module);
        let module = found.unwrap_or_else(|| tree.add(0, "module", module, 0, true));
        let id = tree.add(module as i64, "file", file, 0, true);
        for item in items.split_whitespace() {
            let mut part = item.split(':');
            let (kind, name) = (part.next().unwrap(), part.next().unwrap());
            let lines = part.next().unwrap().parse().unwrap();
            tree.add(id as i64, kind, name, lines, name.len() % 3 != 0);
        }
    }
    let links = USES
        .split_whitespace()
        .map(|line| {
            let (from, rest) = line.split_once('>').unwrap();
            let (to, count) = rest.split_once(':').unwrap();
            json!([
                tree.find(from),
                tree.find(to),
                count.parse::<u32>().unwrap()
            ])
        })
        .collect();

    let places = |list: &[(&str, u32)]| -> Vec<Value> {
        list.iter()
            .map(|&(p, n)| json!([tree.find(p), n]))
            .collect()
    };
    let concept = |name: &str, home: Option<&str>, says: &str, list: &[(&str, u32)]| json!({ "name": name, "home": home.map(|h| tree.find(h)), "says": says, "places": places(list) });
    let concepts = vec![
        concept(
            "money",
            Some("payments/money.ts"),
            "Amounts and currencies. It has a home, but is also worked out by hand elsewhere.",
            &[
                ("payments/money.ts/Money", 9),
                ("payments/money.ts/addMoney", 6),
                ("payments/money.ts/formatMoney", 4),
                ("payments/stripe.ts/toStripeAmount", 5),
                ("cart/cart.ts/cartTotal", 7),
                ("cart/discount.ts/applyDiscount", 8),
                ("orders/order.ts/orderTotal", 6),
                ("orders/refund.ts/refundTotal", 5),
                ("checkout/tax.ts/taxFor", 6),
                ("web/emails.ts/orderEmail", 3),
            ],
        ),
        concept(
            "tax",
            None,
            "Worked out in several places, with no single owner.",
            &[
                ("checkout/tax.ts/taxFor", 14),
                ("checkout/tax.ts/TaxRate", 4),
                ("checkout/tax.ts/roundTax", 5),
                ("orders/order.ts/orderTotal", 7),
                ("orders/refund.ts/refundTotal", 6),
                ("cart/cart.ts/cartTotal", 4),
                ("web/emails.ts/orderEmail", 3),
                ("payments/stripe.ts/readWebhook", 2),
                ("catalog/product.ts/priceOf", 2),
            ],
        ),
        concept(
            "order",
            Some("orders"),
            "What a customer has bought.",
            &[
                ("orders/order.ts/Order", 12),
                ("orders/order.ts/orderTotal", 6),
                ("orders/refund.ts/refundOrder", 9),
                ("orders/fulfilment.ts/shipOrder", 8),
                ("checkout/checkout.ts/placeOrder", 11),
                ("db/orders_repo.ts/insertOrder", 5),
                ("db/orders_repo.ts/loadOrder", 4),
                ("web/routes.ts/orderRoute", 5),
                ("web/emails.ts/orderEmail", 6),
            ],
        ),
        concept(
            "discount",
            Some("cart/discount.ts"),
            "Money taken off.",
            &[
                ("cart/discount.ts/Discount", 6),
                ("cart/discount.ts/applyDiscount", 11),
                ("cart/discount.ts/bestDiscount", 7),
                ("cart/cart.ts/cartTotal", 3),
                ("orders/order.ts/orderTotal", 4),
            ],
        ),
        concept(
            "parcel",
            Some("checkout/shipping.ts"),
            "What is sent.",
            &[
                ("checkout/shipping.ts/Parcel", 5),
                ("checkout/shipping.ts/quoteShipping", 4),
                ("orders/fulfilment.ts/trackParcel", 6),
                ("orders/fulfilment.ts/pickAndPack", 3),
            ],
        ),
        concept(
            "stripe",
            Some("payments/stripe.ts"),
            "One payment company's name.",
            &[
                ("payments/stripe.ts/StripeGateway", 16),
                ("payments/stripe.ts/toStripeAmount", 3),
                ("orders/refund.ts/refundOrder", 4),
            ],
        ),
    ];

    let note = |kind: &str,
                quality: &str,
                weight: f64,
                says: &str,
                why: &str,
                attempt: &str,
                at: &[&str]| {
        json!({ "kind": kind, "quality": quality, "weight": weight, "says": says, "why": why, "try": attempt,
            "at": at.iter().map(|p| tree.find(p)).collect::<Vec<_>>() })
    };
    let notes = vec![
        note(
            "scattered",
            "cohesion",
            0.92,
            "Tax is worked out in five modules and none of them owns it.",
            "A change to how tax is rounded has to be made in every one, and missing one gives totals that do not agree.",
            "Give tax its own module, and have carts, orders, refunds and emails ask it.",
            &[
                "checkout/tax.ts/taxFor",
                "orders/order.ts/orderTotal",
                "orders/refund.ts/refundTotal",
                "cart/cart.ts/cartTotal",
                "web/emails.ts/orderEmail",
            ],
        ),
        note(
            "leak",
            "separation",
            0.81,
            "Refunds speak to Stripe directly.",
            "The rest of the shop goes through the payment gateway, so changing payment company would break refunds only.",
            "Add a refund to PaymentGateway and keep Stripe's amounts inside stripe.ts.",
            &[
                "orders/refund.ts/refundOrder",
                "payments/stripe.ts/toStripeAmount",
            ],
        ),
        note(
            "cycle",
            "coupling",
            0.74,
            "Placing an order and writing its email depend on each other's modules.",
            "Checkout, orders and web cannot be changed or tested one at a time.",
            "Let checkout announce that an order was placed and let web decide what to send.",
            &[
                "checkout/checkout.ts/placeOrder",
                "web/emails.ts/orderEmail",
            ],
        ),
        note(
            "large",
            "modularity",
            0.63,
            "placeOrder does pricing, stock, payment, storage and email.",
            "It is the longest function in the shop and every new step lands in it.",
            "Split it into one step for each thing it does.",
            &["checkout/checkout.ts/placeOrder"],
        ),
        note(
            "wrapper",
            "abstraction",
            0.41,
            "StripeGateway is large and shows its caller Stripe's own shapes.",
            "Code that uses it has to know how Stripe counts money.",
            "Take and return Money at its edges.",
            &["payments/stripe.ts/StripeGateway"],
        ),
    ];
    (links, concepts, notes)
}

const WORDS: &[&str] = &[
    "order", "price", "stock", "cart", "user", "ship", "tax", "refund", "invoice", "coupon",
    "audit", "search", "email", "report", "import", "vendor", "ledger", "quote", "return", "label",
];

fn title(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}

/// Thirty thousand nodes and sixty thousand uses.
fn big(tree: &mut Tree, dice: &mut Dice) -> (Vec<Value>, Vec<Value>, Vec<Value>) {
    const NODES: usize = 30_000;
    const LINKS: usize = 60_000;
    let mut leaves: Vec<(usize, usize)> = Vec::new();
    let mut modules = Vec::new();
    'fill: for m in 0.. {
        let module = tree.add(
            0,
            "module",
            &format!("{}-{}", WORDS[m % WORDS.len()], m / WORDS.len() + 1),
            0,
            true,
        );
        modules.push(module);
        for p in 0..3 + dice.roll(6) {
            let part = tree.add(
                module as i64,
                "module",
                &format!("{}_{p}", WORDS[dice.roll(WORDS.len())]),
                0,
                true,
            );
            for f in 0..4 + dice.roll(12) {
                let name = format!(
                    "{}_{}{f}.ts",
                    WORDS[dice.roll(WORDS.len())],
                    WORDS[dice.roll(WORDS.len())]
                );
                let file = tree.add(part as i64, "file", &name, 0, true);
                for _ in 0..3 + dice.roll(16) {
                    if tree.nodes.len() >= NODES {
                        break 'fill;
                    }
                    let (verb, thing) = (
                        WORDS[dice.roll(WORDS.len())],
                        title(WORDS[dice.roll(WORDS.len())]),
                    );
                    let (kind, name) = match dice.roll(10) {
                        0 => ("type", format!("{}{thing}", title(verb))),
                        1 => ("contract", format!("{}{thing}Port", title(verb))),
                        2 => ("constant", format!("{}_LIMIT", verb.to_uppercase())),
                        _ => ("function", format!("{verb}{thing}")),
                    };
                    let lines = if kind == "constant" {
                        1
                    } else {
                        3 + dice.roll(20) * dice.roll(8)
                    };
                    let id = tree.add(file as i64, kind, &name, lines, dice.roll(2) == 0);
                    leaves.push((id, modules.len() - 1));
                }
            }
        }
    }
    // Most uses stay near home; some go to a few things everyone uses.
    let mut links = Vec::with_capacity(LINKS);
    while links.len() < LINKS {
        let at = dice.roll(leaves.len());
        let to = match dice.roll(10) {
            0..=5 => (at + dice.roll(120))
                .saturating_sub(60)
                .min(leaves.len() - 1),
            6..=7 => dice.roll(400),
            _ => dice.roll(leaves.len()),
        };
        if to != at {
            links.push(json!([leaves[at].0, leaves[to].0, 1 + dice.roll(4)]));
        }
    }
    let concepts = WORDS
        .iter()
        .enumerate()
        .map(|(w, word)| {
            let title = title(word);
            let places: Vec<Value> = leaves
                .iter()
                .filter(|(id, _)| {
                    let name = tree.nodes[*id]["name"].as_str().unwrap();
                    name.starts_with(word) || name.contains(&title)
                })
                .map(|(id, _)| json!([id, 1 + id % 5]))
                .collect();
            json!({ "name": word, "home": (w % 3 != 0).then(|| modules[w % modules.len()]), "places": places,
                "says": "A word found in many modules." })
        })
        .collect();
    let notes = (0..24)
        .map(|k| {
            let at: Vec<usize> = (0..2 + dice.roll(6)).map(|_| leaves[dice.roll(leaves.len())].0).collect();
            let quality = ["modularity", "cohesion", "separation", "abstraction", "coupling"][k % 5];
            json!({ "kind": "tangle", "quality": quality, "weight": 1.0 - k as f64 / 30.0,
                "says": format!("The {} code is spread over modules that do not need each other.", WORDS[k % WORDS.len()]),
                "why": "A change has to be made in each of them.", "try": "Bring it together in one place.", "at": at })
        })
        .collect();
    (links, concepts, notes)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(out) = args.next() else {
        eprintln!("usage: sample FILE.html [big]");
        std::process::exit(2);
    };
    let large = args.next().as_deref() == Some("big");
    let name = if large { "marketplace" } else { "corner-shop" };
    let mut tree = Tree::default();
    tree.add(-1, "module", name, 0, true);
    let mut dice = Dice(0x5eed_1e75);
    let (links, concepts, notes) = if large {
        big(&mut tree, &mut dice)
    } else {
        shop(&mut tree)
    };
    let history: Vec<Value> = [
        ("2026-09-04", "4be1c02", [71, 66, 74, 69, 63, 9]),
        ("2026-10-02", "a90d771", [70, 62, 73, 70, 58, 9]),
        ("2026-10-30", "1c3f9ae", [64, 57, 68, 71, 49, 11]),
        ("2026-11-27", "7d02b4f", [67, 55, 70, 72, 52, 8]),
        ("2026-12-26", "e5a19c3", [73, 58, 69, 74, 61, 5]),
    ]
    .iter()
    .map(|(day, commit, g)| {
        json!({ "at": format!("{day}T10:00:00Z"), "commit": commit, "news": 1, "new": [["src/cart", "src/billing"]],
            "facts": [["Lines", g[0] * 100], ["Directories", g[5]], ["Linked to", g[4]], ["Lines from outside", g[1]]] })
    })
    .collect();
    let data = json!({ "name": name, "at": "2026-12-26T10:00:00Z", "commit": "e5a19c3",
        "nodes": tree.nodes, "links": links, "concepts": concepts, "notes": notes, "history": history });
    std::fs::write(&out, lexis_explorer::page(&data.to_string())).expect("the page can be written");
    println!(
        "{out}: {} nodes, {} links",
        tree.nodes.len(),
        data["links"].as_array().unwrap().len()
    );
}
