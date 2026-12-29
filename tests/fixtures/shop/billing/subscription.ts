// Subscriptions renew every billing period and generate an invoice per renewal.
export type Plan = { planId: string; monthlyPrice: number; trialDays: number; seats: number };

export class Subscription {
  constructor(public customerId: string, public plan: Plan, public startedAt: Date, public cancelled = false) {}

  inTrial(today: Date): boolean {
    const trialEnd = new Date(this.startedAt);
    trialEnd.setDate(trialEnd.getDate() + this.plan.trialDays);
    return today < trialEnd;
  }

  renewalAmount(): number {
    return this.plan.monthlyPrice * this.plan.seats;
  }

  cancel(): void {
    this.cancelled = true;
  }

  upgradePlan(next: Plan): number {
    const proratedCredit = this.renewalAmount() / 2;
    this.plan = next;
    return this.renewalAmount() - proratedCredit;
  }
}
