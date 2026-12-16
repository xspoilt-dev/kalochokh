import { Form, Link, router } from '@inertiajs/react';
import { Eye, Pencil, Trash2 } from 'lucide-react';
import { useState } from 'react';
import { articleUrl, Cover } from '../../../components/ArticleCard';
import { CpLayout, NewStory, statuses, useStaff } from '../../../layouts/CpLayout';
import { relativeTime, dhakaTime } from '../../../lib/newsroom';
import type { Article, Category, Paginated, StaffUser } from '../../../types/news';

const actions = {
    review: 'Submit for review',
    publish: 'Publish',
    draft: 'Move to draft',
    archive: 'Archive',
    feature: 'Mark as featured',
    unfeature: 'Remove from featured',
    breaking: 'Mark as breaking',
    unbreaking: 'Remove from breaking',
    delete: 'Delete permanently',
};

export default function ArticlesIndex({
    articles,
    categories,
    authors,
    filters,
    pendingCount,
}: {
    articles: Paginated<Article>;
    categories: Category[];
    authors: StaffUser[];
    filters: {
        q: string;
        status: string;
        category_id: number | null;
        author_id: number | null;
        placement: string | null;
    };
    pendingCount: number;
}) {
    const { editor } = useStaff();
    const [ids, setIds] = useState<number[]>([]);
    const [action, setAction] = useState('');
    const [busy, setBusy] = useState(false);
    const schedule = filters.status === 'scheduled';
    function run() {
        if (
            !ids.length ||
            !action ||
            !window.confirm(ids.length + ' selected · ' + actions[action as keyof typeof actions] + '?')
        )
            return;
        setBusy(true);
        router.post(
            '/cp/articles/bulk',
            { ids, action },
            {
                preserveScroll: true,
                onSuccess: () => {
                    setIds([]);
                    setAction('');
                },
                onFinish: () => setBusy(false),
            },
        );
    }
    return (
        <CpLayout
            title={schedule ? 'Publishing schedule' : editor ? 'Articles' : 'My articles'}
            pendingCount={pendingCount}
            actions={<NewStory />}
        >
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
                <Form method="get" action="/cp/articles" className="my-5 flex flex-wrap items-center gap-2">
                    <input name="status" type="hidden" value={filters.status} />
                    <input
                        name="q"
                        type="search"
                        className="cp-input min-w-0 flex-1 basis-44"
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
                    <button className="cp-btn">Search</button>
                    <Link href="/cp/articles" className="px-2 text-sm underline">
                        Reset
                    </Link>
                </Form>
                <div className="flex flex-wrap items-center gap-3 border-y border-neutral-200 py-3 text-sm dark:border-neutral-700">
                    {editor && articles.data.length > 0 && (
                        <input
                            type="checkbox"
                            aria-label="Select all"
                            checked={ids.length === articles.data.length}
                            onChange={(e) => setIds(e.target.checked ? articles.data.map((a) => a.id) : [])}
                        />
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
                                Apply
                            </button>
                        </>
                    ) : (
                        articles.total + ' articles'
                    )}
                    {schedule && <span>· Dhaka time</span>}
                </div>
                {articles.data.map((a) => {
                    const edit = editor || a.status === 'draft' || a.status === 'pending_review';
                    const url = '/cp/articles/' + a.id;
                    return (
                        <div className="desk-row flex-wrap" key={a.id}>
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
                            <span className={'state ' + a.status}>{statuses[a.status]}</span>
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
                                    <>
                                        <button
                                            className="cp-btn"
                                            onClick={() => {
                                                const live = a.status === 'published';
                                                if (
                                                    window.confirm(
                                                        live
                                                            ? 'Unpublish this article and move it to drafts?'
                                                            : 'Publish now and share on the selected channels?',
                                                    )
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
                                            className="tool text-red-600"
                                            aria-label="Delete"
                                            title="Delete"
                                            onClick={() => {
                                                if (window.confirm('Permanently delete this article? ' + a.title))
                                                    router.delete(url, { preserveState: false });
                                            }}
                                        >
                                            <Trash2 size={16} />
                                        </button>
                                    </>
                                )}
                            </div>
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
