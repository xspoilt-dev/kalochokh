import { Form, Link, router } from '@inertiajs/react';
import { Ellipsis, Eye, Pencil, Trash2 } from 'lucide-react';
import { useState } from 'react';
import { articleUrl, Cover } from '../../../components/ArticleCard';
import { useDialogs } from '../../../components/Dialogs';
import { CpLayout, NewStory, statuses, useStaff } from '../../../layouts/CpLayout';
import { relativeTime, dhakaTime } from '../../../lib/newsroom';
import type { Article, Category, Paginated, StaffUser } from '../../../types/news';

const actions = {
    review: 'Submit for review',
    publish: 'Publish on website',
    draft: 'Move to draft',
    archive: 'Archive',
    feature: 'Mark as featured',
    unfeature: 'Remove from featured',
    breaking: 'Mark as breaking',
    unbreaking: 'Remove from breaking',
    web: 'Enable website visibility',
    unweb: 'Disable website visibility',
    delete: 'Delete permanently',
};

export default function ArticlesIndex({
    articles,
    categories,
    authors,
    sources,
    filters,
    pendingCount,
}: {
    articles: Paginated<Article>;
    categories: Category[];
    authors: StaffUser[];
    sources: { id: number; name: string }[];
    filters: {
        q: string;
        status: string;
        category_id: number | null;
        author_id: number | null;
        placement: string | null;
        source_id: number | null;
        generation: string | null;
        from: string | null;
        to: string | null;
        sort: string | null;
    };
    pendingCount: number;
}) {
    const { editor } = useStaff();
    const dialogs = useDialogs();
    const [expandedId, setExpandedId] = useState<Article['id'] | null>(null);
    const [ids, setIds] = useState<number[]>([]);
    const [action, setAction] = useState('');
    const [busy, setBusy] = useState(false);
    const [message, setMessage] = useState('');
    const schedule = filters.status === 'scheduled';
    async function run() {
        if (!ids.length || !action) return;
        let confirmation = '';
        if (action === 'delete') {
            if (
                !(await dialogs.confirm({
                    title: 'Delete selected articles?',
                    description: `Permanently delete ${ids.length} articles. This cannot be undone.`,
                    tone: 'danger',
                    requiredText: 'DELETE',
                    confirmLabel: 'Delete articles',
                }))
            )
                return;
            confirmation = 'DELETE';
        } else if (
            !(await dialogs.confirm({
                title: actions[action as keyof typeof actions] + ' articles?',
                description: `Apply this action to ${ids.length} selected articles.`,
                confirmLabel: 'Apply action',
            }))
        )
            return;
        setMessage('');
        setBusy(true);
        router.post(
            '/cp/articles/bulk',
            { ids, action, delete_confirmation: confirmation },
            {
                preserveScroll: true,
                onSuccess: () => {
                    setIds([]);
                    setAction('');
                },
                onFinish: () => setBusy(false),
                onError: (errors) => setMessage(Object.values(errors).join(' ')),
            },
        );
    }
    async function selectMatching() {
        setBusy(true);
        setMessage('');
        try {
            const params = new URLSearchParams();
            Object.entries(filters).forEach(([key, value]) => {
                if (value !== null && value !== '') params.set(key, String(value));
            });
            const response = await fetch('/cp/article-selections?' + params, {
                headers: { Accept: 'application/json' },
            });
            if (!response.ok) throw new Error('Could not select matching articles.');
            const result = (await response.json()) as { ids?: number[]; error?: string };
            if (result.error) throw new Error(result.error);
            setIds(result.ids ?? []);
        } catch (error) {
            setMessage(error instanceof Error ? error.message : 'Could not select matching articles.');
        } finally {
            setBusy(false);
        }
    }
    return (
        <CpLayout title={schedule ? 'Publishing schedule' : editor ? 'Articles' : 'My articles'} actions={<NewStory />}>
            <section className="panel">
                <div className="flex flex-wrap gap-2 border-b border-neutral-200 dark:border-neutral-700">
                    {Object.entries({ all: 'All', ...statuses }).map(([status, label]) => (
                        <Link
                            key={status}
                            className={
                                'border-b-2 px-3 py-2 font-semibold ' +
                                (filters.status === status
                                    ? 'border-brand-red text-brand-red dark:text-red-400'
                                    : 'border-transparent')
                            }
                            href="/cp/articles"
                            data={{ ...filters, status }}
                        >
                            {label}
                            {status === 'pending_review' && pendingCount ? ' (' + pendingCount + ')' : ''}
                        </Link>
                    ))}
                </div>
                <Form method="get" action="/cp/articles" className="my-5 space-y-3">
                    <input name="status" type="hidden" value={filters.status} />
                    <div className="grid gap-3 sm:grid-cols-[minmax(0,2fr)_minmax(0,1fr)_auto]">
                        <input
                            name="q"
                            type="search"
                            className="cp-input min-w-0"
                            aria-label="Search articles"
                            defaultValue={filters.q}
                            placeholder="Headline, summary or tag"
                        />
                        <select
                            name="category_id"
                            className="cp-input"
                            aria-label="Categories"
                            defaultValue={filters.category_id ?? ''}
                        >
                            <option value="">All categories</option>
                            {categories.map((c) => (
                                <option key={c.id} value={c.id}>
                                    {c.name_bn}
                                </option>
                            ))}
                        </select>
                        <button className="cp-btn">Apply filters</button>
                    </div>
                    <details
                        className="rounded-lg border border-neutral-200 px-3 py-2 dark:border-neutral-700"
                        open={Boolean(
                            filters.source_id ||
                            filters.author_id ||
                            filters.placement ||
                            filters.generation ||
                            filters.from ||
                            filters.to ||
                            filters.sort,
                        )}
                    >
                        <summary className="cursor-pointer text-sm font-semibold">More filters and sorting</summary>
                        <div className="mt-3 grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
                            {editor && (
                                <select
                                    name="source_id"
                                    className="cp-input"
                                    aria-label="Source"
                                    defaultValue={filters.source_id ?? ''}
                                >
                                    <option value="">All sources</option>
                                    {sources.map((source) => (
                                        <option key={source.id} value={source.id}>
                                            {source.name}
                                        </option>
                                    ))}
                                </select>
                            )}
                            <select
                                name="generation"
                                className="cp-input"
                                aria-label="Writing status"
                                defaultValue={filters.generation ?? ''}
                            >
                                <option value="">All writing types</option>
                                <option value="ai">AI assisted</option>
                                <option value="manual">Human or source lead</option>
                                <option value="queued">Writing queued</option>
                                <option value="failed">Writing failed</option>
                            </select>
                            <label className="text-xs font-semibold">
                                Created from
                                <input
                                    type="date"
                                    name="from"
                                    className="cp-input mt-1 block w-full"
                                    defaultValue={filters.from ?? ''}
                                />
                            </label>
                            <label className="text-xs font-semibold">
                                Created through
                                <input
                                    type="date"
                                    name="to"
                                    className="cp-input mt-1 block w-full"
                                    defaultValue={filters.to ?? ''}
                                />
                            </label>
                            <select
                                name="sort"
                                className="cp-input"
                                aria-label="Sort articles"
                                defaultValue={filters.sort ?? ''}
                            >
                                <option value="">Recently updated</option>
                                <option value="oldest">Oldest update</option>
                                <option value="newest">Newest created</option>
                                <option value="views">Most viewed</option>
                            </select>
                            {editor && (
                                <>
                                    <select
                                        name="author_id"
                                        className="cp-input"
                                        aria-label="Author"
                                        defaultValue={filters.author_id ?? ''}
                                    >
                                        <option value="">All authors</option>
                                        {authors.map((a) => (
                                            <option key={a.id} value={a.id}>
                                                {a.name}
                                            </option>
                                        ))}
                                    </select>
                                    <select
                                        name="placement"
                                        className="cp-input"
                                        aria-label="Featured"
                                        defaultValue={filters.placement ?? ''}
                                    >
                                        <option value="">All placements</option>
                                        <option value="featured">Featured</option>
                                        <option value="breaking">Breaking</option>
                                    </select>
                                </>
                            )}
                        </div>
                    </details>
                    {(filters.q ||
                        filters.category_id ||
                        filters.source_id ||
                        filters.author_id ||
                        filters.placement ||
                        filters.generation ||
                        filters.from ||
                        filters.to ||
                        filters.sort) && (
                        <Link href="/cp/articles" className="px-2 text-sm underline">
                            Clear filters
                        </Link>
                    )}
                </Form>
                <div className="flex flex-wrap items-center gap-3 border-y border-neutral-200 py-3 text-sm dark:border-neutral-700">
                    {editor && articles.data.length > 0 && (
                        <input
                            type="checkbox"
                            id="select-page"
                            aria-label="Select this page"
                            checked={articles.data.every((article) => ids.includes(article.id))}
                            onChange={(e) => {
                                const pageIds = articles.data.map((article) => article.id);
                                setIds(
                                    e.target.checked
                                        ? [...new Set([...ids, ...pageIds])]
                                        : ids.filter((id) => !pageIds.includes(id)),
                                );
                            }}
                        />
                    )}
                    {editor && articles.data.length > 0 && (
                        <label htmlFor="select-page" className="cursor-pointer">
                            Select page
                        </label>
                    )}
                    {editor && ids.length > 0 && articles.total > articles.data.length && (
                        <button type="button" className="underline" disabled={busy} onClick={selectMatching}>
                            Select all matching
                        </button>
                    )}
                    {ids.length ? (
                        <>
                            {ids.length} selected
                            <select
                                aria-label="Bulk action"
                                className="cp-input"
                                value={action}
                                onChange={(e) => setAction(e.target.value)}
                            >
                                <option value="">Choose an action</option>
                                {Object.entries(actions).map(([value, label]) => (
                                    <option value={value} key={value}>
                                        {label}
                                    </option>
                                ))}
                            </select>
                            <button className="cp-btn" disabled={!action || busy} onClick={run}>
                                {busy ? 'Working…' : 'Apply'}
                            </button>
                            <button
                                type="button"
                                className="underline"
                                onClick={() => {
                                    setIds([]);
                                    setAction('');
                                }}
                            >
                                Clear selection
                            </button>
                        </>
                    ) : (
                        articles.total + ' articles'
                    )}
                    {schedule && <span>· Dhaka time</span>}
                </div>
                {message && (
                    <p role="alert" className="py-2 text-sm text-red-600">
                        {message}
                    </p>
                )}
                {articles.data.map((a) => {
                    const edit = editor || a.status === 'draft' || a.status === 'pending_review';
                    const url = '/cp/articles/' + a.id;
                    return (
                        <div className="desk-row flex-wrap" data-selected={ids.includes(a.id)} key={a.id}>
                            {editor && (
                                <input
                                    type="checkbox"
                                    checked={ids.includes(a.id)}
                                    aria-label={a.title}
                                    onChange={(e) =>
                                        setIds(e.target.checked ? [...ids, a.id] : ids.filter((id) => id !== a.id))
                                    }
                                />
                            )}
                            <Cover article={a} className="hidden aspect-[1.5] max-w-20 rounded sm:block" />
                            <div className="min-w-[55%] flex-1 sm:min-w-40">
                                <Link href={edit ? url + '/edit' : articleUrl(a)} className="font-semibold">
                                    {a.title}
                                </Link>
                                <small>
                                    {[
                                        a.category?.name_bn,
                                        a.author?.name,
                                        a.source_name,
                                        a.is_ai_assisted && 'AI assisted',
                                        a.draft_generation_status === 'queued' && 'Writing queued',
                                        a.draft_generation_status === 'failed' && 'Writing failed',
                                        relativeTime(a.updated_at),
                                        a.is_breaking && 'Breaking',
                                        a.is_featured && 'Featured',
                                        a.status === 'published' && a.views_count + ' views',
                                    ]
                                        .filter(Boolean)
                                        .join(' · ')}
                                </small>
                                {a.status === 'scheduled' && (
                                    <p className="text-sm text-blue-600">
                                        {dhakaTime(a.scheduled_at)}{' '}
                                        {a.scheduled_at && Date.parse(a.scheduled_at) < Date.now() ? ' · Overdue' : ''}
                                    </p>
                                )}
                            </div>
                            {a.status === 'published' && !a.publish_web ? (
                                <div className="flex items-center gap-2">
                                    <span className="text-xs font-semibold text-amber-700 dark:text-amber-300">
                                        Published · Website off
                                    </span>
                                    {editor && (
                                        <button
                                            className="cp-btn"
                                            type="button"
                                            onClick={async () => {
                                                if (
                                                    await dialogs.confirm({
                                                        title: 'Show on website?',
                                                        description: a.title,
                                                        confirmLabel: 'Show on website',
                                                    })
                                                )
                                                    router.post(
                                                        '/cp/articles/bulk',
                                                        { ids: [a.id], action: 'web' },
                                                        {
                                                            preserveScroll: true,
                                                            onError: (errors) =>
                                                                setMessage(Object.values(errors).join(' ')),
                                                        },
                                                    );
                                            }}
                                        >
                                            Show on website
                                        </button>
                                    )}
                                </div>
                            ) : (
                                <span className={'state ' + a.status}>{statuses[a.status]}</span>
                            )}
                            <div className="flex items-center">
                                <Link href={articleUrl(a)} className="tool" title="Preview" aria-label="Preview">
                                    <Eye size={17} />
                                </Link>
                                {edit && (
                                    <Link href={url + '/edit'} className="tool" title="Edit" aria-label="Edit">
                                        <Pencil size={16} />
                                    </Link>
                                )}
                                {editor && (
                                    <button
                                        type="button"
                                        className="tool"
                                        title="More actions"
                                        aria-label={'More actions for ' + a.title}
                                        aria-expanded={expandedId === a.id}
                                        onClick={() => setExpandedId(expandedId === a.id ? null : a.id)}
                                    >
                                        <Ellipsis size={18} />
                                    </button>
                                )}
                            </div>
                            {editor && expandedId === a.id && (
                                <div className="flex w-full flex-wrap items-center justify-end gap-3">
                                    <button
                                        className="cp-btn"
                                        onClick={async () => {
                                            setExpandedId(null);
                                            const live = a.status === 'published';
                                            if (
                                                await dialogs.confirm({
                                                    title: live ? 'Move article to drafts?' : 'Publish article?',
                                                    description: live
                                                        ? 'This removes the article from the public site.'
                                                        : 'Publish on the website and share on any selected social channels.',
                                                    confirmLabel: live ? 'Move to draft' : 'Publish',
                                                })
                                            )
                                                router.visit(url + '/publish', {
                                                    method: live ? 'delete' : 'post',
                                                    preserveScroll: true,
                                                    preserveState: false,
                                                });
                                        }}
                                    >
                                        {a.status === 'published' ? 'Move to draft' : 'Publish'}
                                    </button>
                                    <button
                                        className="cp-btn gap-2 text-red-600"
                                        aria-label="Delete"
                                        title="Delete"
                                        onClick={async () => {
                                            setExpandedId(null);
                                            if (
                                                await dialogs.confirm({
                                                    title: 'Delete article?',
                                                    description: `“${a.title}” will be permanently deleted.`,
                                                    tone: 'danger',
                                                    confirmLabel: 'Delete article',
                                                })
                                            )
                                                router.delete(url, { preserveState: false });
                                        }}
                                    >
                                        <Trash2 size={16} /> Delete
                                    </button>
                                </div>
                            )}
                        </div>
                    );
                })}
                {!articles.data.length && <p className="py-12 text-center text-neutral-500">No articles found.</p>}
                {articles.last_page > 1 && (
                    <div className="mt-4 flex items-center justify-center gap-5">
                        {articles.prev_page_url && <Link href={articles.prev_page_url}>← Previous</Link>}
                        {articles.current_page} / {articles.last_page}
                        {articles.next_page_url && <Link href={articles.next_page_url}>Next →</Link>}
                    </div>
                )}
            </section>
        </CpLayout>
    );
}
