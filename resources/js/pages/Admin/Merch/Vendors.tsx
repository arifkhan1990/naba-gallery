import { useForm } from '@inertiajs/react';
import { Loader2, Save, Store } from 'lucide-react';

import AdminLayout from '../../../components/admin/AdminLayout';
import type { MerchVendor } from '../../../types';

interface Props {
    vendors: MerchVendor[];
}

export default function AdminMerchVendors({ vendors }: Props) {
    return (
        <AdminLayout title="Print partners" subtitle="Local production partners and their portal access">
            <div className="grid gap-4 xl:grid-cols-2">
                {vendors.map((vendor) => (
                    <VendorForm key={vendor.id} vendor={vendor} />
                ))}
            </div>

            {vendors.length === 0 && (
                <div className="rounded-2xl border border-dashed border-white/10 px-6 py-16 text-center text-xs text-white/40">
                    <Store className="mx-auto size-7 text-white/20" />
                    <p className="mt-3">No print partners configured. Run `merch:seed` or add one in the database.</p>
                </div>
            )}

            <p className="mt-4 max-w-2xl text-[11px] leading-relaxed text-white/30">
                A partner needs a member account to open the print queue. Enter that member's email below; the member
                will see a “Print queue” link in the site header. Capabilities is a comma-separated list of mockups
                (`tshirt`, `hoodie`, `mug`, `poster`, `tote`, `cap`, `notebook`) or `all`.
            </p>
        </AdminLayout>
    );
}

function VendorForm({ vendor }: { vendor: MerchVendor }) {
    const form = useForm({
        name: vendor.name,
        email: vendor.email ?? '',
        phone: vendor.phone ?? '',
        city: vendor.city ?? '',
        user_email: vendor.user?.email ?? '',
        capabilities: Array.isArray(vendor.capabilities) ? vendor.capabilities.join(', ') : '',
        active: vendor.active,
    });

    function save(event: React.FormEvent) {
        event.preventDefault();
        form.put(`/admin/merch/vendors/${vendor.id}`);
    }

    return (
        <form onSubmit={save} className="rounded-2xl border border-white/10 bg-white/[0.03] p-5">
            <div className="flex items-start justify-between gap-3">
                <div>
                    <h2 className="text-sm font-semibold">{vendor.name}</h2>
                    <p className="mt-0.5 text-[10px] text-white/30">/{vendor.slug}</p>
                </div>
                <span
                    className={`rounded-full px-2 py-0.5 text-[10px] font-semibold ${
                        vendor.active ? 'bg-emerald-400/10 text-emerald-300' : 'bg-white/5 text-white/30'
                    }`}
                >
                    {vendor.active ? 'Active' : 'Paused'}
                </span>
            </div>

            <div className="mt-4 grid gap-2 sm:grid-cols-2">
                <input
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                    className="admin-field"
                    placeholder="Partner name"
                />
                <input
                    value={form.data.city}
                    onChange={(event) => form.setData('city', event.target.value)}
                    className="admin-field"
                    placeholder="City"
                />
                <input
                    value={form.data.email}
                    onChange={(event) => form.setData('email', event.target.value)}
                    className="admin-field"
                    placeholder="Operations email"
                />
                <input
                    value={form.data.phone}
                    onChange={(event) => form.setData('phone', event.target.value)}
                    className="admin-field"
                    placeholder="Phone"
                />
                <input
                    value={form.data.user_email}
                    onChange={(event) => form.setData('user_email', event.target.value)}
                    className="admin-field sm:col-span-2"
                    placeholder="Portal member email"
                />
                <input
                    value={form.data.capabilities}
                    onChange={(event) => form.setData('capabilities', event.target.value)}
                    className="admin-field sm:col-span-2"
                    placeholder="Capabilities: all, or tshirt, mug, poster"
                />
            </div>

            {Object.values(form.errors).length > 0 && (
                <p className="mt-2 text-[11px] font-medium text-red-400">{Object.values(form.errors)[0]}</p>
            )}

            <div className="mt-3 flex items-center justify-between">
                <label className="flex items-center gap-2 text-xs text-white/60">
                    <input
                        type="checkbox"
                        checked={form.data.active}
                        onChange={(event) => form.setData('active', event.target.checked)}
                        className="size-4 accent-[#f2b34b]"
                    />
                    Accepting jobs
                </label>
                <button
                    type="submit"
                    disabled={form.processing}
                    className="inline-flex h-8 items-center gap-1.5 rounded-full bg-white px-3 text-[11px] font-semibold text-black transition hover:bg-[#f2b34b] disabled:opacity-50"
                >
                    {form.processing ? <Loader2 className="size-3.5 animate-spin" /> : <Save className="size-3.5" />}
                    Save partner
                </button>
            </div>
        </form>
    );
}
