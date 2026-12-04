import { Link } from '@inertiajs/react';
import { ArrowLeft, Printer } from 'lucide-react';

import type { MerchOrder } from '../../types';
import { formatDateTime, formatMoney } from '../../lib/utils';

interface Props {
    order: MerchOrder;
    seller_name: string;
    seller_url: string;
}

export default function MerchInvoice({ order, seller_name, seller_url }: Props) {
    const items = order.items ?? [];

    return (
        <div className="min-h-screen bg-[#f4f1ea] px-4 py-8 text-[#17140f] print:bg-white print:p-0">
            <div className="mx-auto max-w-3xl">
                <div className="mb-4 flex items-center justify-between print:hidden">
                    <Link
                        href={`/merch/orders/${order.reference}`}
                        className="inline-flex items-center gap-1.5 text-xs text-[#625c52] hover:text-[#17140f]"
                    >
                        <ArrowLeft className="size-3.5" />
                        Back to order
                    </Link>
                    <button
                        type="button"
                        onClick={() => window.print()}
                        className="inline-flex h-9 items-center gap-2 rounded-full bg-[#17140f] px-4 text-xs font-semibold text-white"
                    >
                        <Printer className="size-3.5" />
                        Print / save PDF
                    </button>
                </div>

                <article className="rounded-2xl bg-white p-8 shadow-sm print:rounded-none print:p-0 print:shadow-none">
                    <header className="flex items-start justify-between gap-6 border-b border-[#ded7c8] pb-6">
                        <div>
                            <p className="font-serif text-3xl tracking-tight">{seller_name}</p>
                            <p className="mt-1 text-[11px] text-[#625c52]">{seller_url}</p>
                            <p className="mt-3 text-[11px] leading-relaxed text-[#625c52]">
                                Made-to-order merchandise
                                <br />
                                Dhaka, Bangladesh
                            </p>
                        </div>
                        <div className="text-right">
                            <p className="text-[10px] font-bold uppercase tracking-[0.2em] text-[#625c52]">Invoice</p>
                            <p className="mt-1 font-mono text-sm">{order.reference}</p>
                            <p className="mt-2 text-[11px] text-[#625c52]">{formatDateTime(order.placed_at)}</p>
                            <p className="mt-1 text-[11px] uppercase tracking-wide text-[#625c52]">
                                {order.payment_method === 'cod' ? 'Cash on delivery' : 'Paid by wallet'} ·{' '}
                                {order.payment_status}
                            </p>
                        </div>
                    </header>

                    <section className="grid gap-6 border-b border-[#ded7c8] py-6 sm:grid-cols-2">
                        <div>
                            <p className="text-[10px] font-bold uppercase tracking-[0.18em] text-[#625c52]">
                                Billed to
                            </p>
                            <p className="mt-2 text-sm font-semibold">{order.contact_name}</p>
                            <p className="mt-1 text-[11px] leading-relaxed text-[#625c52]">
                                {order.address_line}
                                <br />
                                {order.city}
                                {order.postal_code ? `, ${order.postal_code}` : ''}
                                <br />
                                {order.country}
                                <br />
                                {order.contact_phone}
                            </p>
                        </div>
                        <div className="sm:text-right">
                            <p className="text-[10px] font-bold uppercase tracking-[0.18em] text-[#625c52]">Delivery</p>
                            <p className="mt-2 text-[11px] leading-relaxed text-[#625c52]">
                                {order.status === 'delivered' ? 'Delivered' : 'Printed on demand'}
                                <br />
                                {order.tracking_number
                                    ? `${order.courier} · ${order.tracking_number}`
                                    : 'Tracking will be added when shipped'}
                            </p>
                        </div>
                    </section>

                    <table className="mt-6 w-full text-left text-xs">
                        <thead>
                            <tr className="border-b border-[#ded7c8] text-[10px] uppercase tracking-[0.14em] text-[#625c52]">
                                <th className="pb-2">Item</th>
                                <th className="pb-2 text-center">Qty</th>
                                <th className="pb-2 text-right">Unit</th>
                                <th className="pb-2 text-right">Amount</th>
                            </tr>
                        </thead>
                        <tbody>
                            {items.map((item) => (
                                <tr key={item.id} className="border-b border-[#eee8dc] align-top">
                                    <td className="py-3">
                                        <p className="font-semibold">{item.snapshot.photo_title}</p>
                                        <p className="mt-0.5 text-[10px] text-[#625c52]">
                                            {item.snapshot.product_name} · {item.snapshot.variant_name}
                                        </p>
                                        <p className="text-[10px] text-[#625c52]">
                                            Photograph by {item.snapshot.photo_author}
                                        </p>
                                    </td>
                                    <td className="py-3 text-center">{item.quantity}</td>
                                    <td className="py-3 text-right">
                                        {formatMoney(item.unit_price_cents, item.currency)}
                                    </td>
                                    <td className="py-3 text-right font-medium">
                                        {formatMoney(item.unit_price_cents * item.quantity, item.currency)}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>

                    <section className="ml-auto mt-5 w-full max-w-xs space-y-1.5 text-xs">
                        <div className="flex justify-between text-[#625c52]">
                            <span>Subtotal</span>
                            <span>{formatMoney(order.subtotal_cents, order.currency)}</span>
                        </div>
                        <div className="flex justify-between text-[#625c52]">
                            <span>Shipping</span>
                            <span>{formatMoney(order.shipping_cents, order.currency)}</span>
                        </div>
                        <div className="flex justify-between border-t border-[#ded7c8] pt-2 text-sm font-semibold">
                            <span>Total</span>
                            <span>{formatMoney(order.total_cents, order.currency)}</span>
                        </div>
                        {order.charge_currency !== order.currency && (
                            <div className="flex justify-between text-[10px] text-[#625c52]">
                                <span>Wallet charge</span>
                                <span>{formatMoney(order.charge_cents, order.charge_currency)}</span>
                            </div>
                        )}
                    </section>

                    <footer className="mt-8 border-t border-[#ded7c8] pt-4 text-[10px] leading-relaxed text-[#625c52]">
                        Made to order by a Naba print partner. This invoice is issued by {seller_name}. Prices include
                        applicable platform services; import duties and local taxes are the buyer's responsibility.
                        Questions: merch@naba.gallery.
                    </footer>
                </article>
            </div>
        </div>
    );
}
