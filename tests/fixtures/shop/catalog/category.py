"""Category trees group products for browsing; each category has a parent category."""


class Category:
    def __init__(self, slug: str, title: str, parent_category=None):
        self.slug = slug
        self.title = title
        self.parent_category = parent_category
        self.products = []

    def breadcrumb(self):
        trail, node = [], self
        while node is not None:
            trail.append(node.title)
            node = node.parent_category
        return list(reversed(trail))

    def add_product(self, product):
        self.products.append(product)

    def product_count(self):
        return len(self.products)
