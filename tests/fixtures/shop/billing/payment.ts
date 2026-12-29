import { Invoice } from "./invoice";

// A payment settles all or part of an invoice. Overpayment becomes customer credit.
export interface Payment { invoiceId: string; customerId: string; amount: number; method: "card" | "transfer" }

export function applyPayment(invoice: Invoice, payment: Payment, credit: Map<string, number>): number {
  const owed = invoice.grandTotal();
  const remaining = owed - payment.amount;
  if (remaining < 0) {
    const balance = credit.get(payment.customerId) ?? 0;
    credit.set(payment.customerId, balance - remaining);
    return 0;
  }
  return remaining;
}

export function settleInvoice(invoice: Invoice, payments: Payment[]): boolean {
  const paid = payments.reduce((sum, p) => sum + p.amount, 0);
  return paid >= invoice.grandTotal();
}
