"""Inventory tracks stock levels per product sku in each warehouse."""


class Inventory:
    def __init__(self):
        self.stock = {}

    def receive(self, sku: str, warehouse: str, quantity: int):
        key = (sku, warehouse)
        self.stock[key] = self.stock.get(key, 0) + quantity

    def reserve(self, sku: str, warehouse: str, quantity: int) -> bool:
        key = (sku, warehouse)
        if self.stock.get(key, 0) < quantity:
            return False
        self.stock[key] -= quantity
        return True

    def stock_level(self, sku: str) -> int:
        return sum(q for (s, _warehouse), q in self.stock.items() if s == sku)

    def needs_restock(self, sku: str, reorder_point: int) -> bool:
        return self.stock_level(sku) < reorder_point
