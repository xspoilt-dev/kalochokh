import { Link, router } from '@inertiajs/react';
import { ArrowRight, CalendarClock, Eye, FilePen, ClipboardList, Newspaper, Check } from 'lucide-react';
import { CpLayout, NewStory, statuses, useStaff } from '../../layouts/CpLayout';
import { articleUrl } from '../../components/ArticleCard';
import { relativeTime, dhakaTime } from '../../lib/newsroom';
import type { Article, SocialDispatch } from '../../types/news';

interface Stats {
    pendingCount: number;
    draftCount: number;
    publishedCount: number;
    scheduledCount: number;
    totalViews: number;
    activeSourcesCount: number;
    categoriesCount: number;
    dispatchesSent: number;
}

function StoryRows({ articles, review = false }: { articles: Article[]; review?: boolean }) {
    const { editor } = useStaff();
    if (!articles.length) return <p className="py-4 text-sm text-neutral-500">No articles yet.</p>;
    return articles.map((a) => (
        <div className="desk-row" key={a.id}>
            <Link
                className="flex-1"
                href={
                    editor || ['draft', 'pending_review'].includes(a.status)
                        ? '/cp/articles/' + a.id + '/edit'
                        : articleUrl(a)
                }
            >
                <small>
                    {a.category?.name_bn} · {relativeTime(a.updated_at)}
                </small>
                {a.title}
            </Link>
            {review ? (
                <button
                    className="cp-btn"
                    onClick={() => {
                        if (window.confirm('Publish this article and share it on the selected channels?'))
                            router.post('/cp/articles/' + a.id + '/publish', {}, { preserveScroll: true });
                    }}
                >
                    <Check size={16} />
                    Publish
                </button>
            ) : (
                <span className={'state ' + a.status}>{statuses[a.status]}</span>
            )}
        </div>
    ));
}

export default function Dashboard({
    stats,
    integrations = {},
    reviewQueue = [],
    recentArticles,
    recentDispatches = [],
    scheduled = [],
    topStories = [],
}: {
    stats?: Stats;
    integrations?: Record<string, boolean>;
    reviewQueue?: Article[];
    recentArticles: Article[];
    recentDispatches?: (SocialDispatch & { article?: Article | null })[];
    scheduled?: Article[];
    topStories?: Article[];
}) {
    if (!stats)
        return (
            <CpLayout title="My desk" actions={<NewStory />}>
                <section className="panel">
                    <h2>My recent articles</h2>
                    <StoryRows articles={recentArticles} />
                </section>
            </CpLayout>
        );
    const cards = [
        ['In review', stats.pendingCount, 'pending_review', ClipboardList],
        ['Draft', stats.draftCount, 'draft', FilePen],
        ['Scheduled', stats.scheduledCount, 'scheduled', CalendarClock],
        ['Published', stats.publishedCount, 'published', Newspaper],
    ] as const;
    return (
        <CpLayout title="Newsroom" actions={<NewStory />} pendingCount={stats.pendingCount}>
            <div className="panel mb-6 grid grid-cols-2 gap-y-5 sm:grid-cols-4">
                {cards.map(([label, count, status, Icon]) => (
                    <Link
                        key={status}
                        className="border-l border-neutral-200 px-4 first:border-none sm:px-6 dark:border-neutral-700"
                        href={'/cp/articles?status=' + status}
                    >
                        <div className="mb-2 flex items-center gap-2 text-sm text-neutral-600 dark:text-neutral-300">
                            <Icon size={17} />
                            {label}
                        </div>
                        <strong className="text-3xl">{count}</strong>
                    </Link>
                ))}
            </div>
            <div className="grid items-start gap-6 xl:grid-cols-[1.65fr_1fr]">
                <div className="grid min-w-0 gap-6">
                    <section className="panel">
                        <h2>
                            <Link href="/cp/articles?status=pending_review">
                                Review queue <ArrowRight size={17} />
                            </Link>
                        </h2>
                        <StoryRows articles={reviewQueue} review />
                    </section>
                    <section className="panel">
                        <h2>
                            <Link href="/cp/articles">
                                Recent edits <ArrowRight size={17} />
                            </Link>
                        </h2>
                        <StoryRows articles={recentArticles} />
                    </section>
                    <section className="panel">
                        <h2>Social posts · {stats.dispatchesSent} sent</h2>
                        {recentDispatches.map((d) => (
                            <Link className="desk-row" key={d.id} href={'/cp/articles/' + d.article_id + '/edit'}>
                                <span className="flex-1">
                                    <small>
                                        {d.platform} · {relativeTime(d.created_at)}
                                    </small>
                                    {d.article?.title}
                                    {d.error_message && <small>{d.error_message}</small>}
                                </span>
                                <span className={'state ' + d.status}>{d.status}</span>
                            </Link>
                        ))}
                        {!recentDispatches.length && <p className="text-sm text-neutral-500">No social posts yet.</p>}
                    </section>
                </div>
                <div className="grid min-w-0 gap-6">
                    <section className="panel">
                        <h2>
                            <Link href="/cp/articles?status=scheduled">
                                Publishing schedule <ArrowRight size={17} />
                            </Link>
                        </h2>
                        {scheduled.length ? (
                            scheduled.map((a) => (
                                <Link className="desk-row" key={a.id} href={'/cp/articles/' + a.id + '/edit'}>
                                    <span>
                                        <small>
                                            {dhakaTime(a.scheduled_at)}{' '}
                                            {a.scheduled_at && Date.parse(a.scheduled_at) < Date.now()
                                                ? ' · Overdue'
                                                : ''}
                                        </small>
                                        {a.title}
                                    </span>
                                </Link>
                            ))
                        ) : (
                            <p className="text-sm text-neutral-500">No articles scheduled.</p>
                        )}
                        <Link className="cp-btn mt-4" href="/cp/front-page">
                            <Newspaper size={16} />
                            Homepage editor
                        </Link>
                    </section>
                    <section className="panel">
                        <h2>Most read</h2>
                        <div className="mb-4 flex items-center gap-2 text-sm text-neutral-500">
                            <Eye size={17} />
                            Total views {stats.totalViews.toLocaleString('en-US')}
                        </div>
                        {topStories.map((a) => (
                            <Link
                                key={a.id}
                                href={'/cp/articles/' + a.id + '/edit'}
                                className="mb-4 block text-sm leading-relaxed font-medium"
                            >
                                {a.title}
                                <div className="mt-1 flex items-center gap-3">
                                    <span className="h-1 flex-1 bg-neutral-200">
                                        <span
                                            className="block h-1 bg-brand-red"
                                            style={{
                                                width:
                                                    (100 * a.views_count) / Math.max(topStories[0].views_count, 1) +
                                                    '%',
                                            }}
                                        />
                                    </span>
                                    {a.views_count.toLocaleString('en-US')}
                                </div>
                            </Link>
                        ))}
                    </section>
                    <section className="panel">
                        <h2>Integrations</h2>
                        <p className="mb-4 text-sm">
                            Active feeds · {stats.activeSourcesCount} · Categories · {stats.categoriesCount}
                        </p>
                        {Object.entries(integrations).map(([name, on]) => (
                            <div className="flex justify-between py-1.5 text-sm capitalize" key={name}>
                                {name}
                                <span className={on ? 'text-emerald-700' : 'text-neutral-500'}>
                                    {on ? 'Configured' : 'Not set up'}
                                </span>
                            </div>
                        ))}
                    </section>
                </div>
            </div>
        </CpLayout>
    );
}
