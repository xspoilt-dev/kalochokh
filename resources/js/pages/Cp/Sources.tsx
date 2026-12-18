import { EditorDialog } from '../../components/EditorDialog';

import { Form, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import { CpLayout } from '../../layouts/CpLayout';
import { useDialogs } from '../../components/Dialogs';
import { relativeTime } from '../../lib/newsroom';
import type { Category, NewsSource } from '../../types/news';

export default function Sources({ sources, categories }: { sources: NewsSource[]; categories: Category[] }) {
    const dialogs = useDialogs();
    const [editing, setEditing] = useState<NewsSource | null>(null);
    const [bbcPreset, setBbcPreset] = useState(false);
    const formKey = editing ? 'edit-' + editing.id : bbcPreset ? 'bbc' : 'new';

    const toggleActive = (source: NewsSource) => {
        router.put(
            `/cp/sources/${source.id}`,
            {
                name: source.name,
                feed_url: source.feed_url,
                source_type: source.source_type,
                default_category_id: source.default_category_id,
                automation_mode: source.automation_mode,
                is_active: !source.is_active,
            },
            { preserveScroll: true },
        );
    };

    const removeSource = async (source: NewsSource) => {
        if (
            !(await dialogs.confirm({
                title: 'Delete feed?',
                description: `Delete “${source.name}” from your sources?`,
                tone: 'danger',
                confirmLabel: 'Delete feed',
            }))
        ) {
            return;
        }
        router.delete(`/cp/sources/${source.id}`, { preserveScroll: true });
    };

    const [showForm, setShowForm] = useState(false);
    function closeForm() {
        setShowForm(false);
        setEditing(null);
        setBbcPreset(false);
    }
    return (
        <CpLayout
            title="News feeds"
            actions={
                <button type="button" className="cp-primary" onClick={() => setShowForm(true)}>
                    Add feed
                </button>
            }
        >
            <div>
                {showForm && (
                    <EditorDialog label={editing ? 'Edit feed' : 'Add feed'} onClose={closeForm}>
                        <h2 className="mb-1 font-display text-lg font-bold">{editing ? 'Edit feed' : 'New feed'}</h2>
                        <p className="mb-4 text-xs text-neutral-500">
                            Paste a direct RSS or Atom feed URL. After saving, choose Scan source to preview articles
                            and images.
                        </p>

                        <div className="mb-4 flex flex-wrap gap-3">
                            <button
                                type="button"
                                className="cp-btn"
                                onClick={() => {
                                    setEditing(null);
                                    setBbcPreset(true);
                                }}
                            >
                                Use BBC Bangla preset
                            </button>
                            {(editing || bbcPreset) && (
                                <button
                                    type="button"
                                    className="text-sm underline"
                                    onClick={() => {
                                        setEditing(null);
                                        setBbcPreset(false);
                                    }}
                                >
                                    Clear form
                                </button>
                            )}
                        </div>
                        <Form
                            key={formKey}
                            action={editing ? '/cp/sources/' + editing.id : '/cp/sources'}
                            method={editing ? 'put' : 'post'}
                            resetOnSuccess
                            onSuccess={closeForm}
                            className="space-y-3.5"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <div>
                                        <label className="mb-1 block text-xs font-semibold">Source name</label>
                                        <input
                                            type="text"
                                            name="name"
                                            defaultValue={editing?.name ?? (bbcPreset ? 'BBC Bangla' : '')}
                                            required
                                            placeholder="Enter a feed name"
                                            className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                        />
                                        {errors.name && <p className="mt-1 text-xs text-[#E10600]">{errors.name}</p>}
                                    </div>

                                    <div>
                                        <label className="mb-1 block text-xs font-semibold">Feed or website URL</label>
                                        <input
                                            type="url"
                                            name="feed_url"
                                            defaultValue={
                                                editing?.feed_url ??
                                                (bbcPreset ? 'https://news-api-v2.vercel.app/api/news' : '')
                                            }
                                            required
                                            placeholder="https://example.com/rss.xml"
                                            className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                        />
                                        {errors.feed_url && (
                                            <p className="mt-1 text-xs text-[#E10600]">{errors.feed_url}</p>
                                        )}
                                    </div>

                                    <div className="grid grid-cols-2 gap-3">
                                        <div>
                                            <label className="mb-1 block text-xs font-semibold">Feed type</label>
                                            <select
                                                name="source_type"
                                                defaultValue={editing?.source_type ?? (bbcPreset ? 'api' : 'rss')}
                                                className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                            >
                                                <option value="rss">RSS / Atom</option>
                                                <option value="api">JSON API</option>
                                                <option value="web">Website headings (HTTPS)</option>
                                            </select>
                                        </div>
                                        <div>
                                            <label className="mb-1 block text-xs font-semibold">Default category</label>
                                            <select
                                                name="default_category_id"
                                                defaultValue={editing?.default_category_id ?? categories[0]?.id ?? ''}
                                                className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                            >
                                                {categories.map((c) => (
                                                    <option key={c.id} value={c.id}>
                                                        {c.name_bn}
                                                    </option>
                                                ))}
                                            </select>
                                        </div>
                                    </div>

                                    <input
                                        type="hidden"
                                        name="automation_mode"
                                        value={editing?.automation_mode ?? 'review_required'}
                                    />
                                    <p className="text-sm text-neutral-500">
                                        Imports create source-linked leads for review. No AI calls or automatic
                                        publication.
                                    </p>

                                    <label className="flex items-center gap-2 text-xs font-medium">
                                        <input
                                            type="checkbox"
                                            name="is_active"
                                            value="1"
                                            defaultChecked={editing?.is_active ?? true}
                                            className="rounded border-neutral-300 text-[#E10600]"
                                        />
                                        <span>Enable this feed</span>
                                    </label>

                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="w-full rounded-xl bg-[#E10600] py-2.5 text-sm font-bold text-white hover:opacity-90"
                                    >
                                        {processing ? 'Saving…' : editing ? 'Save feed' : 'Add feed'}
                                    </button>
                                </>
                            )}
                        </Form>
                    </EditorDialog>
                )}
                <section className="rounded-2xl border border-neutral-200 bg-white p-5 dark:border-neutral-800 dark:bg-[#14161D]">
                    <h2 className="mb-4 font-display text-lg font-bold">Connected feeds</h2>

                    {sources.length === 0 ? (
                        <p className="py-10 text-center text-sm text-neutral-500">No feeds connected.</p>
                    ) : (
                        <div className="divide-y divide-neutral-100 dark:divide-neutral-800">
                            {sources.map((source) => (
                                <div
                                    key={source.id}
                                    className="flex flex-col gap-3 py-4 first:pt-0 last:pb-0 sm:flex-row sm:items-center sm:justify-between"
                                >
                                    <div className="min-w-0 flex-1">
                                        <div className="flex flex-wrap items-center gap-2">
                                            <h3 className="font-display text-base font-bold">{source.name}</h3>
                                            <span className="rounded-full bg-amber-100 px-2 py-0.5 text-[11px] font-semibold text-amber-800">
                                                Review required
                                            </span>
                                            {source.category && (
                                                <span className="rounded bg-neutral-100 px-2 py-0.5 text-[11px] dark:bg-neutral-800">
                                                    {source.category.name_bn}
                                                </span>
                                            )}
                                        </div>
                                        <p className="mt-1 truncate text-xs text-neutral-500">{source.feed_url}</p>
                                        <div className="mt-1 flex flex-wrap items-center gap-3 text-[11px] text-neutral-400">
                                            <span>
                                                Last import{' '}
                                                {source.last_fetched_at
                                                    ? relativeTime(source.last_fetched_at)
                                                    : 'Never'}
                                            </span>
                                            {source.last_error && (
                                                <span className="text-[#E10600]">Error · {source.last_error}</span>
                                            )}
                                        </div>
                                    </div>

                                    <div className="flex shrink-0 items-center gap-2 text-xs font-semibold">
                                        <button
                                            type="button"
                                            onClick={() => {
                                                setEditing(source);
                                                setShowForm(true);
                                                setBbcPreset(false);
                                            }}
                                            className="rounded-lg border border-neutral-200 px-3 py-1.5 dark:border-neutral-700"
                                        >
                                            Edit
                                        </button>
                                        {source.is_active && source.source_type !== 'manual' && (
                                            <Link
                                                href={'/cp/news-scrap?source_id=' + source.id}
                                                className="rounded-lg bg-[#0D0E12] px-3 py-1.5 text-white hover:bg-[#E10600]"
                                            >
                                                Scan source
                                            </Link>
                                        )}
                                        <button
                                            type="button"
                                            onClick={() => toggleActive(source)}
                                            className="rounded-lg border border-neutral-200 px-3 py-1.5 dark:border-neutral-700"
                                        >
                                            {source.is_active ? 'Pause' : 'Resume'}
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => removeSource(source)}
                                            className="rounded-lg px-2 py-1.5 text-red-600 hover:bg-red-50 dark:hover:bg-red-950/40"
                                        >
                                            Delete
                                        </button>
                                    </div>
                                </div>
                            ))}
                        </div>
                    )}
                </section>
            </div>
        </CpLayout>
    );
}
