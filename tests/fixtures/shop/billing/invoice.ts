// Invoices are issued to a customer at the end of each billing period.
export interface InvoiceLine { productSku: string; quantity: number; unitPrice: number; taxRate: number }

export class Invoice {
  constructor(public customerId: string, public lines: InvoiceLine[], public dueDate: Date) {}

  subtotal(): number {
    return this.lines.reduce((sum, line) => sum + line.quantity * line.unitPrice, 0);
  }

  taxTotal(): number {
    return this.lines.reduce((sum, line) => sum + line.quantity * line.unitPrice * line.taxRate, 0);
  }

  grandTotal(): number {
    return this.subtotal() + this.taxTotal();
  }

  isOverdue(today: Date): boolean {
    return today > this.dueDate;
  }
}

export function issueInvoice(customerId: string, lines: InvoiceLine[], termsDays: number): Invoice {
  const due = new Date();
  due.setDate(due.getDate() + termsDays);
  return new Invoice(customerId, lines, due);
}
