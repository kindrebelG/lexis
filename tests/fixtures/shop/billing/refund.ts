import { Invoice } from "./invoice";
import { Payment } from "./payment";

// Refunds reverse a payment against an invoice and restore customer credit.
export interface Refund { paymentId: string; invoiceId: string; amount: number; reason: string }

export function refundPayment(invoice: Invoice, payment: Payment, reason: string): Refund {
  const amount = Math.min(payment.amount, invoice.grandTotal());
  return { paymentId: payment.invoiceId + ":refund", invoiceId: payment.invoiceId, amount, reason };
}

export function partialRefund(payment: Payment, fraction: number): number {
  return payment.amount * fraction;
}
