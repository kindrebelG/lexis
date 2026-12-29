"""Merchandising picks featured products per category and builds bundles."""


def featured_products(products, category, limit=4):
    in_category = [p for p in products if p.category == category]
    return sorted(in_category, key=lambda p: p.list_price, reverse=True)[:limit]


def build_bundle(products, discount_percent):
    bundle_price = sum(p.discounted_price(discount_percent) for p in products)
    return {"skus": [p.sku for p in products], "bundle_price": bundle_price, "category": products[0].category}


def restock_candidates(inventory, products, reorder_point):
    return [p.sku for p in products if inventory.needs_restock(p.sku, reorder_point)]
