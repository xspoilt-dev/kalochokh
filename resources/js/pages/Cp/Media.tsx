import { Form, Link, router, usePage } from '@inertiajs/react';
import { type ChangeEvent, useState } from 'react';

import { CpLayout, useStaff, isImageCleaner } from '../../layouts/CpLayout';
import { useDialogs } from '../../components/Dialogs';
import { relativeTime } from '../../lib/newsroom';
import type { MediaAsset, Paginated } from '../../types/news';

import { ImageCleaner } from '../../components/ImageCleaner';

function getXsrfToken(): string {
    if (typeof document === 'undefined') {
        return '';
    }
    const match = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/);
    return match ? decodeURIComponent(match[1]) : '';
}

export default function Media({ assets, q }: { assets: Paginated<MediaAsset>; q: string }) {
    if (isImageCleaner(usePage().url)) return <ImageCleaner assets={assets.data} />;
    return <MediaLibrary assets={assets} q={q} />;
}
function MediaLibrary({ assets, q }: { assets: Paginated<MediaAsset>; q: string }) {
    const dialogs = useDialogs();
    const { user, editor } = useStaff();
    const [uploading, setUploading] = useState(false);
    const [copiedId, setCopiedId] = useState<number | null>(null);

    const handleUpload = async (e: ChangeEvent<HTMLInputElement>) => {
        const file = e.target.files?.[0];
        if (!file) {
            return;
        }
        setUploading(true);
        try {
            const payload = new FormData();
            payload.append('image', file);
            const res = await fetch('/cp/uploads', {
                method: 'POST',
                headers: {
                    'X-XSRF-TOKEN': getXsrfToken(),
                    Accept: 'application/json',
                },
                body: payload,
            });
            if (res.ok) {
                router.reload({ only: ['assets'] });
            }
        } finally {
            setUploading(false);
            e.target.value = '';
        }
    };

    const copyUrl = async (asset: MediaAsset) => {
        if (typeof window === 'undefined') {
            return;
        }
        try {
            await navigator.clipboard.writeText(asset.url);
            setCopiedId(asset.id);
            setTimeout(() => setCopiedId(null), 1800);
        } catch {
            // Clipboard unavailable
        }
    };

    const removeAsset = async (asset: MediaAsset) => {
        if (
            !(await dialogs.confirm({
                title: 'Remove media?',
                description: `Remove “${asset.filename}” from the media library?`,
                tone: 'danger',
                confirmLabel: 'Remove media',
            }))
        ) {
            return;
        }
        router.delete(`/cp/media/${asset.id}`, { preserveScroll: true });
    };

    return (
        <CpLayout
            title="Media library"
            actions={
                <label className="cursor-pointer rounded-xl bg-[#E10600] px-4 py-2 text-sm font-bold text-white hover:opacity-90">
                    {uploading ? 'Uploading…' : '+ Upload image'}
                    <input
                        type="file"
                        accept="image/*"
                        disabled={uploading}
                        onChange={handleUpload}
                        className="hidden"
                    />
                </label>
            }
        >
            <Form action="/cp/media" method="get" className="mb-6 flex gap-2">
                <input
                    className="cp-input min-w-0 flex-1"
                    defaultValue={q}
                    type="search"
                    name="q"
                    placeholder="File name or caption"
                    aria-label="Search media"
                />
                <button className="cp-btn">Search</button>
                {q && (
                    <Link className="cp-btn" href="/cp/media">
                        Reset
                    </Link>
                )}
            </Form>
            {assets.data.length === 0 ? (
                <div className="rounded-2xl border border-dashed border-neutral-300 bg-white p-14 text-center dark:border-neutral-800 dark:bg-[#14161D]">
                    <p className="font-display text-lg font-bold">
                        {q ? 'No matching images' : 'Your media library is empty'}
                    </p>
                    <p className="mt-1 text-sm text-neutral-500">
                        {q ? 'Try another file name or caption.' : 'Upload an image to use it in your articles.'}
                    </p>
                </div>
            ) : (
                <div className="grid gap-5 sm:grid-cols-2 lg:grid-cols-4">
                    {assets.data.map((asset) => (
                        <div
                            key={asset.id}
                            className="overflow-hidden rounded-2xl border border-neutral-200 bg-white dark:border-neutral-800 dark:bg-[#14161D]"
                        >
                            <div className="aspect-16/10 w-full overflow-hidden bg-neutral-100 dark:bg-neutral-900">
                                <img src={asset.url} alt={asset.filename} className="h-full w-full object-cover" />
                            </div>
                            <div className="p-3.5 text-xs">
                                <p className="truncate font-bold text-neutral-900 dark:text-white">{asset.filename}</p>
                                <p className="mt-0.5 text-neutral-500">
                                    {Math.max(1, Math.round(asset.size_bytes / 1024))} KB •{' '}
                                    {relativeTime(asset.created_at)}
                                </p>
                                {editor || user?.id === asset.uploaded_by ? (
                                    <details className="mt-2">
                                        <summary className="cursor-pointer font-medium">
                                            {asset.caption ? 'Edit caption' : 'Add caption'}
                                        </summary>
                                        <Form
                                            action={'/cp/media/' + asset.id}
                                            method="put"
                                            options={{ preserveScroll: true }}
                                            className="mt-3"
                                        >
                                            {({ processing, errors }) => (
                                                <>
                                                    <textarea
                                                        name="caption"
                                                        aria-label="Caption"
                                                        defaultValue={asset.caption ?? ''}
                                                        placeholder="Image caption"
                                                        className="cp-input w-full"
                                                        maxLength={255}
                                                    />
                                                    <button
                                                        disabled={processing}
                                                        className="py-2 text-sm font-medium underline"
                                                    >
                                                        Save caption
                                                    </button>
                                                    {errors.caption}
                                                </>
                                            )}
                                        </Form>
                                    </details>
                                ) : (
                                    <p>{asset.caption}</p>
                                )}
                                <div className="mt-3 flex items-center justify-between gap-2 font-semibold">
                                    <button
                                        type="button"
                                        onClick={() => copyUrl(asset)}
                                        className="flex-1 rounded-lg bg-neutral-900 py-1.5 text-white hover:bg-[#E10600] dark:bg-neutral-800"
                                    >
                                        {copiedId === asset.id ? 'Copied' : 'Copy URL'}
                                    </button>
                                    <button
                                        type="button"
                                        hidden={!editor && user?.id !== asset.uploaded_by}
                                        onClick={() => removeAsset(asset)}
                                        className="rounded-lg px-2.5 py-1.5 text-red-600 hover:bg-red-50 dark:hover:bg-red-950/40"
                                    >
                                        Delete
                                    </button>
                                </div>
                                <Link
                                    className="mt-3 block text-sm font-semibold text-brand-red underline"
                                    href={'/cp/photo-cards?media_id=' + asset.id}
                                >
                                    Create photo card
                                </Link>
                            </div>
                        </div>
                    ))}
                </div>
            )}

            {assets.last_page > 1 && (
                <div className="mt-6 flex items-center justify-center gap-2">
                    {assets.prev_page_url && (
                        <Link
                            href={assets.prev_page_url}
                            className="rounded-lg border border-neutral-200 bg-white px-4 py-2 text-xs font-semibold dark:border-neutral-800 dark:bg-[#14161D]"
                        >
                            ← Previous
                        </Link>
                    )}
                    <span className="px-3 text-xs text-neutral-500">
                        Page {assets.current_page} / {assets.last_page}
                    </span>
                    {assets.next_page_url && (
                        <Link
                            href={assets.next_page_url}
                            className="rounded-lg border border-neutral-200 bg-white px-4 py-2 text-xs font-semibold dark:border-neutral-800 dark:bg-[#14161D]"
                        >
                            Next →
                        </Link>
                    )}
                </div>
            )}
        </CpLayout>
    );
}
