import { Form, Link, usePage } from '@inertiajs/react';
import { PublicLayout } from '../../layouts/PublicLayout';
import { StoryList } from '../../components/StoryList';
import { toBanglaDigits } from '../../lib/bangla';
import type { Article, Paginated, SharedPageProps } from '../../types/news';

export default function Search({
    query,
    articles,
    categoryId,
    popular,
}: {
    query: string;
    articles: Paginated<Article>;
    categoryId: number | null;
    popular: boolean;
}) {
    const { navCategories = [] } = usePage<SharedPageProps>().props;
    return (
        <PublicLayout>
            <div className="mx-auto max-w-5xl">
                <h1 className="mb-6 font-serif text-3xl font-bold">সংবাদ আর্কাইভ</h1>
                <Form
                    action="/search"
                    method="get"
                    className="grid gap-2 sm:grid-cols-[1fr_auto_auto_auto] [&_input]:border [&_input]:p-3 [&_select]:border [&_select]:bg-white [&_select]:p-3 dark:[&_select]:bg-neutral-900"
                >
                    <input
                        type="search"
                        name="q"
                        aria-label="খবর খুঁজুন"
                        placeholder="খবর বা বিষয় লিখুন"
                        defaultValue={query}
                    />
                    <select name="category_id" aria-label="বিভাগ" defaultValue={categoryId ?? ''}>
                        <option value="">সব বিভাগ</option>
                        {navCategories.map((c) => (
                            <option key={c.id} value={c.id}>
                                {c.name_bn}
                            </option>
                        ))}
                    </select>
                    <select name="sort" aria-label="সাজান" defaultValue={popular ? 'popular' : 'latest'}>
                        <option value="latest">সর্বশেষ</option>
                        <option value="popular">সর্বাধিক পঠিত</option>
                    </select>
                    <button className="bg-brand-red px-6 py-3 font-semibold text-white">খুঁজুন</button>
                </Form>
                <div className="mt-6 flex items-center justify-between border-b border-neutral-300 pb-3">
                    <span>
                        {query && '“' + query + '” · '}
                        {toBanglaDigits(articles.total)}টি সংবাদ
                    </span>
                    {(query || categoryId || popular) && (
                        <Link href="/search" className="text-brand-red">
                            সব দেখুন
                        </Link>
                    )}
                </div>
                <StoryList articles={articles} />
            </div>
        </PublicLayout>
    );
}
