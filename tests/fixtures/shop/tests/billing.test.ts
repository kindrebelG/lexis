import { issueInvoice } from "../billing/invoice";
// fixtureonlyword appears only in tests, which are excluded by default
test("fixtureonlyword invoice total", () => { expect(issueInvoice("c1", [], 30).grandTotal()).toBe(0); });
