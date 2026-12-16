import { Link, router, useForm } from '@inertiajs/react';
import { ArrowDown, ArrowUp, Plus, X } from 'lucide-react';
import { useState } from 'react';
import { CpLayout } from '../../layouts/CpLayout';
import { Cover } from '../../components/ArticleCard';
import { relativeTime } from '../../lib/newsroom';
import type { Article } from '../../types/news';

export default function FrontPage({ articles, selected, q }: { articles: Article[]; selected: Article[]; q: string }) {
    const [picks, setPicks] = useState(selected);
    const [term, setTerm] = useState(q);
    const form = useForm({ ids: selected.map((a) => a.id) });
    function change(next: Article[]) {
        setPicks(next);
        form.setData(
            'ids',
            next.map((a) => a.id),
        );
    }
    function move(index: number, step: number) {
        const next = [...picks];
        next.splice(index + step, 0, ...next.splice(index, 1));
        change(next);
    }
    const dirty = picks.map((a) => a.id).join() !== selected.map((a) => a.id).join();
    return (
        <CpLayout
            title="Homepage editor"
            actions={
                <div className="flex gap-2">
                    <Link className="cp-btn" href="/">
                        View homepage
                    </Link>
                    <button
                        className="cp-primary"
                        disabled={!dirty || form.processing}
                        onClick={() => form.put('/cp/front-page')}
                    >
                        Save changes
                    </button>
                </div>
            }
        >
            <div className="grid items-start gap-6 lg:grid-cols-2">
                <section className="panel">
                    <h2>Story order</h2>
                    <p className="mb-4 text-sm leading-relaxed text-neutral-500">
                        The first article leads the homepage. Empty slots show featured articles first, then the latest
                        news.
                    </p>
                    {form.errors.ids && (
                        <p role="alert" className="text-red-600">
                            {form.errors.ids}
                        </p>
                    )}
                    {['Lead story', 'Second story', 'Third story'].map((label, i) => {
                        const item = picks[i];
                        return (
                            <div key={label} className="border-t border-neutral-200 py-4 dark:border-neutral-700">
                                <div className="mb-2 flex items-center justify-between gap-2">
                                    <strong className="text-sm text-brand-red dark:text-red-400">{label}</strong>
                                    {item && (
                                        <div className="flex">
                                            <button
                                                className="tool"
                                                disabled={!i}
                                                aria-label={'Move up · ' + label}
                                                onClick={() => move(i, -1)}
                                            >
                                                <ArrowUp size={17} />
                                            </button>
                                            <button
                                                className="tool"
                                                disabled={i === picks.length - 1}
                                                aria-label={'Move down · ' + label}
                                                onClick={() => move(i, 1)}
                                            >
                                                <ArrowDown size={17} />
                                            </button>
                                            <button
                                                className="tool"
                                                aria-label={'Remove · ' + label}
                                                onClick={() => change(picks.filter((a) => a.id !== item.id))}
                                            >
                                                <X size={17} />
                                            </button>
                                        </div>
                                    )}
                                </div>
                                {item ? (
                                    <div className="flex items-start gap-4">
                                        <Cover article={item} className="aspect-video max-w-24" />
                                        <h3 className="font-semibold">{item.title}</h3>
                                    </div>
                                ) : (
                                    <p className="text-sm text-neutral-500">Automatic selection</p>
                                )}
                            </div>
                        );
                    })}
                    <div className="flex flex-wrap gap-3">
                        <button className="cp-btn" disabled={!picks.length} onClick={() => change([])}>
                            Reset to automatic
                        </button>
                        {dirty && (
                            <button className="cp-btn" onClick={() => change(selected)}>
                                Cancel
                            </button>
                        )}
                    </div>
                </section>
                <section className="panel">
                    <h2>Choose published articles</h2>
                    <form
                        className="mb-3 flex gap-2"
                        onSubmit={(e) => {
                            e.preventDefault();
                            router.get(
                                '/cp/front-page',
                                { q: term },
                                { preserveState: true, preserveScroll: true, replace: true },
                            );
                        }}
                    >
                        <input
                            className="cp-input min-w-0 flex-1"
                            type="search"
                            placeholder="Search headlines"
                            aria-label="Search headlines"
                            value={term}
                            onChange={(e) => setTerm(e.target.value)}
                        />
                        <button className="cp-btn">Search</button>
                    </form>
                    {picks.length === 3 && <p className="text-sm text-neutral-500">Remove a story to add another.</p>}
                    {!articles.length && <p>No articles found.</p>}
                    {articles.map((a) => (
                        <button
                            className="desk-row w-full text-left"
                            key={a.id}
                            disabled={picks.length === 3 || picks.some((p) => p.id === a.id)}
                            onClick={() => change([...picks, a])}
                        >
                            <span className="flex-1">
                                <small>
                                    {a.category?.name_bn} · {relativeTime(a.published_at)}
                                </small>
                                {a.title}
                            </span>
                            {picks.some((p) => p.id === a.id) ? 'Selected' : <Plus size={17} />}
                        </button>
                    ))}
                </section>
            </div>
        </CpLayout>
    );
}
