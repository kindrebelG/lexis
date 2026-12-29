import { S3Client, PutObjectCommand } from "@aws-sdk/client-s3";
import { Invoice } from "./invoice";

// Exports an invoice PDF straight to an S3 bucket. Domain logic and AWS plumbing in one place.
const s3 = new S3Client({ region: process.env.AWS_REGION });

export async function exportInvoice(invoice: Invoice, bucket: string): Promise<string> {
  const key = `invoices/${invoice.customerId}/${invoice.dueDate.toISOString()}.json`;
  const body = JSON.stringify({ customer: invoice.customerId, total: invoice.grandTotal(), tax: invoice.taxTotal() });
  await s3.send(new PutObjectCommand({ Bucket: bucket, Key: key, Body: body, ContentType: "application/json" }));
  const url = `https://${bucket}.s3.amazonaws.com/${key}`;
  return url;
}

export async function exportOverdueInvoices(invoices: Invoice[], bucket: string, today: Date) {
  const overdue = invoices.filter((invoice) => invoice.isOverdue(today));
  const urls = await Promise.all(overdue.map((invoice) => exportInvoice(invoice, bucket)));
  return { bucket, region: process.env.AWS_REGION, urls, customerCount: new Set(overdue.map((i) => i.customerId)).size };
}
