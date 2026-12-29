"""Products in the catalog: each product has a sku, a category and a list price."""
from dataclasses import dataclass, field


@dataclass
class Product:
    sku: str
    title: str
    category: str
    list_price: float
    tags: list = field(default_factory=list)

    def discounted_price(self, discount_percent: float) -> float:
        return round(self.list_price * (1 - discount_percent / 100), 2)

    def in_category(self, category: str) -> bool:
        return self.category == category


def products_in_category(products, category):
    return [product for product in products if product.in_category(category)]
