import { Link, router } from '@inertiajs/react';
import { useState } from 'react';

import { CpLayout, useStaff } from '../../layouts/CpLayout';
import { useDialogs } from '../../components/Dialogs';
import type { NewsSource } from '../../types/news';

type Entry = {
    image_url: string | null;
    article_id: number | null;
    title: string;
    link: string;
    imported: boolean;
    can_generate: boolean;
};
type Mode = 'single' | 'bulk' | 'all';

export default function NewsScrap({
    sources,
    entries,
    error,
    source_id,
    providers,
}: {
    sources: NewsSource[];
    entries: Entry[];
    error: string | null;
    source_id: number | null;
    providers: { id: number; name: string }[];
}) {
    const dialogs = useDialogs();
    const { admin } = useStaff();
    const [source, setSource] = useState(source_id ? String(source_id) : '');
    const [mode, setMode] = useState<Mode>('single');
    const [selected, setSelected] = useState<string[]>([]);
    const [busy, setBusy] = useState(false);
    const [formError, setFormError] = useState('');
    const [provider, setProvider] = useState('');
    const current = source_id !== null && String(source_id) === source;
    const available = current ? entries.filter((entry) => !entry.imported || (provider && entry.can_generate)) : [];

    function scan() {
        setSelected([]);
        setFormError('');
        router.get(
            '/cp/news-scrap',
            { source_id: source },
            {
                preserveState: true,
                onStart: () => setBusy(true),
                onFinish: () => setBusy(false),
            },
        );
    }

    async function importArticles() {
        if (
            provider &&
            !(await dialogs.confirm({
                title: 'Queue AI writing?',
                description: 'Source material will be sent to the selected provider. Token charges may apply.',
                confirmLabel: 'Queue writing',
            }))
        )
            return;
        setFormError('');
        router.post(
            '/cp/news-scrap',
            { source_id: Number(source), mode, links: selected, provider_id: provider ? Number(provider) : null },
            {
                onStart: () => setBusy(true),
                onFinish: () => setBusy(false),
                onError: (errors) =>
                    setFormError(
                        String(errors.links ?? errors.source_id ?? errors.provider_id ?? 'Import failed. Scan again.'),
                    ),
            },
        );
    }

    return (
        <CpLayout
            title="Import news"
            actions={
                <Link className="cp-btn" href="/cp/sources">
                    Manage RSS &amp; sources
                </Link>
            }
        >
            <div className="space-y-5">
                <section className="rounded-xl border border-neutral-200 bg-white p-5 dark:border-neutral-800 dark:bg-[#14161D]">
                    <h2 className="text-lg font-bold">Scan a news source</h2>
                    <p className="mb-4 text-sm text-neutral-500">
                        Open a story in the editor or import several into the review queue.
                    </p>
                    <div className="flex flex-wrap items-end gap-3">
                        <label className="min-w-56 flex-1 text-sm font-semibold">
                            Source
                            <select
                                className="mt-1 block w-full rounded-lg border border-neutral-300 bg-transparent p-2.5 dark:border-neutral-700"
                                value={source}
                                onChange={(event) => {
                                    setSource(event.target.value);
                                    setSelected([]);
                                }}
                            >
                                <option value="">Select a source</option>
                                {sources
                                    .filter((item) => item.source_type !== 'manual')
                                    .map((item) => (
                                        <option key={item.id} value={item.id}>
                                            {item.name}
                                        </option>
                                    ))}
                            </select>
                        </label>
                        <button type="button" className="cp-primary" disabled={!source || busy} onClick={scan}>
                            {busy ? 'Working…' : 'Scan source'}
                        </button>
                    </div>
                    {!sources.some((item) => item.source_type !== 'manual') && (
                        <p className="mt-3 text-sm text-neutral-500">
                            <Link className="underline" href="/cp/sources">
                                Add an active source
                            </Link>{' '}
                            to start scanning.
                        </p>
                    )}
                    {current && error && (
                        <p role="alert" className="mt-3 text-red-600">
                            {error}
                        </p>
                    )}
                </section>
                {current && !error && (
                    <section className="rounded-xl border border-neutral-200 bg-white p-5 dark:border-neutral-800 dark:bg-[#14161D]">
                        <div className="mb-4 flex flex-wrap items-end justify-between gap-3">
                            <div>
                                <h2 className="text-lg font-bold">Discovered articles</h2>
                                <p className="text-sm text-neutral-500">
                                    {entries.length} found · {available.length} available ·{' '}
                                    <strong aria-live="polite">
                                        {mode === 'all' ? 'All available' : selected.length} selected
                                    </strong>
                                </p>
                            </div>
                            <label className="text-sm font-semibold">
                                Import mode
                                <select
                                    className="mt-1 block rounded-lg border border-neutral-300 bg-transparent p-2 dark:border-neutral-700"
                                    value={mode}
                                    onChange={(event) => {
                                        setMode(event.target.value as Mode);
                                        setSelected([]);
                                    }}
                                >
                                    <option value="single">Single article</option>
                                    <option value="bulk">Bulk selection</option>
                                    <option value="all">All articles in source</option>
                                </select>
                            </label>
                        </div>
                        {mode === 'bulk' && (
                            <button
                                type="button"
                                className="mb-3 text-sm font-semibold underline"
                                onClick={() =>
                                    setSelected(
                                        selected.length === available.length ? [] : available.map((e) => e.link),
                                    )
                                }
                            >
                                {selected.length === available.length ? 'Clear selection' : 'Select all available'}
                            </button>
                        )}
                        <div className="max-h-[45vh] overflow-y-auto divide-y divide-neutral-200 dark:divide-neutral-800">
                            {entries.map((entry) => (
                                <label
                                    key={entry.link}
                                    className={`flex items-start gap-3 rounded-md border-l-4 p-3 ${selected.includes(entry.link) || (mode === 'all' && available.includes(entry)) ? 'border-red-600 bg-red-50 dark:bg-red-950/40' : 'border-transparent'} ${available.includes(entry) ? 'cursor-pointer' : ''}`}
                                >
                                    {mode !== 'all' && (
                                        <input
                                            className="mt-1 size-4 shrink-0 accent-red-700"
                                            type={mode === 'single' ? 'radio' : 'checkbox'}
                                            name="article"
                                            disabled={entry.imported && !(provider && entry.can_generate)}
                                            checked={selected.includes(entry.link)}
                                            onChange={(event) =>
                                                setSelected(
                                                    mode === 'single'
                                                        ? [entry.link]
                                                        : event.target.checked
                                                          ? [...selected, entry.link]
                                                          : selected.filter((link) => link !== entry.link),
                                                )
                                            }
                                        />
                                    )}
                                    {entry.image_url && (
                                        <img
                                            src={entry.image_url}
                                            alt=""
                                            loading="lazy"
                                            referrerPolicy="no-referrer"
                                            className="hidden h-14 w-20 rounded-md object-cover sm:block"
                                            onError={(e) => e.currentTarget.removeAttribute('src')}
                                        />
                                    )}
                                    <span className="min-w-0 flex-1">
                                        <span className="block font-medium">{entry.title}</span>
                                        <span title={entry.link} className="block truncate text-xs text-neutral-500">
                                            {entry.link}
                                        </span>
                                        {entry.imported && (
                                            <span className="text-xs text-neutral-500">
                                                {provider && entry.can_generate
                                                    ? 'Existing lead · ready to write'
                                                    : 'Already imported'}
                                            </span>
                                        )}
                                    </span>
                                    {entry.article_id && (
                                        <Link
                                            href={'/cp/articles/' + entry.article_id + '/edit'}
                                            className="cp-btn shrink-0"
                                            onClick={(e) => e.stopPropagation()}
                                        >
                                            Open editor
                                        </Link>
                                    )}
                                </label>
                            ))}
                            {entries.length === 0 && (
                                <p className="py-4 text-sm text-neutral-500">No article links found.</p>
                            )}
                        </div>
                        {formError && (
                            <p role="alert" className="text-sm text-red-600">
                                {formError}
                            </p>
                        )}
                        {mode === 'all' && (
                            <p className="mt-3 text-sm text-neutral-500">
                                Queues every link currently available in the feed or page, including links beyond this
                                preview.
                            </p>
                        )}
                        <div className="mt-4 space-y-2 rounded-lg border border-neutral-200 p-4 dark:border-neutral-700">
                            <label className="block text-sm font-semibold">
                                Draft writing
                                <select
                                    value={provider}
                                    onChange={(e) => {
                                        setProvider(e.target.value);
                                        if (!e.target.value)
                                            setSelected((old) =>
                                                old.filter((link) =>
                                                    entries.some((item) => item.link === link && !item.imported),
                                                ),
                                            );
                                    }}
                                    className="mt-1 block w-full rounded-lg border border-neutral-300 bg-transparent p-2 dark:border-neutral-700"
                                >
                                    <option value="">Full text · no AI</option>
                                    {providers.map((item) => (
                                        <option key={item.id} value={item.id}>
                                            Write with {item.name}
                                        </option>
                                    ))}
                                </select>
                            </label>
                            <p className="text-xs text-neutral-500">
                                AI writing uses paid tokens and sends source material to your provider. Drafts remain in
                                review.
                                {providers.length === 0 && (
                                    <>
                                        {' '}
                                        {admin ? (
                                            <>
                                                Configure an enabled provider in{' '}
                                                <Link href="/cp/llm-providers" className="underline">
                                                    AI providers
                                                </Link>{' '}
                                                first.
                                            </>
                                        ) : (
                                            ' Ask an administrator to configure an AI provider.'
                                        )}
                                    </>
                                )}
                            </p>
                        </div>
                        <button
                            type="button"
                            className="cp-primary mt-4"
                            disabled={
                                busy || (mode === 'all' ? !entries.length : !available.length || !selected.length)
                            }
                            onClick={importArticles}
                        >
                            {provider
                                ? 'Import and queue writing'
                                : mode === 'all'
                                  ? 'Queue full source import'
                                  : mode === 'single'
                                    ? 'Import and open editor'
                                    : `Import ${selected.length} selected`}
                        </button>
                    </section>
                )}
            </div>
        </CpLayout>
    );
}
