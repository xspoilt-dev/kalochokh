import { Link } from '@inertiajs/react';
import { ArrowRight, ChevronRight } from 'lucide-react';
import { useState } from 'react';
import { ArticleCard, articleUrl } from '../../components/ArticleCard';
import { PublicLayout } from '../../layouts/PublicLayout';
import { formatRelativeBanglaTime, toBanglaDigits } from '../../lib/bangla';
import type { Article, Category } from '../../types/news';

export default function Home({
    heroSlides: headlines,
    latest,
    gridArticles,
    mostRead,
    categorySections,
}: {
    heroSlides: Article[];
    latest: Article[];
    gridArticles: Article[];
    mostRead: Article[];
    categorySections: { category: Category; articles: Article[] }[];
}) {
    const [popular, setPopular] = useState(true);
    const [lead, ...side] = headlines;

    return (
        <PublicLayout>
            {lead ? (
                <div className={'front ' + (side.length ? '' : 'single')}>
                    <ArticleCard article={lead} variant="lead" />
                    {side.length > 0 && (
                        <div className="support">
                            {side.map((article) => (
                                <ArticleCard key={article.id} article={article} variant="side" />
                            ))}
                        </div>
                    )}
                    <aside className="wire">
                        <div className="flex border-b border-neutral-300 dark:border-neutral-700">
                            {['সর্বশেষ', 'সর্বাধিক পঠিত'].map((label, i) => (
                                <button
                                    key={label}
                                    type="button"
                                    aria-pressed={popular === Boolean(i)}
                                    onClick={() => setPopular(Boolean(i))}
                                >
                                    {label}
                                </button>
                            ))}
                        </div>
                        <ol>
                            {(popular ? mostRead : latest).slice(0, 5).map((item, i) => (
                                <li key={item.id}>
                                    <Link href={articleUrl(item)} className="flex gap-3">
                                        <span className="rank">{toBanglaDigits(i + 1)}</span>
                                        <div>
                                            <h3>{item.title}</h3>
                                            <p className="mt-1 text-[13px] text-neutral-500 dark:text-neutral-400">
                                                {popular
                                                    ? toBanglaDigits(item.views_count) + ' বার পঠিত'
                                                    : formatRelativeBanglaTime(item.published_at)}
                                            </p>
                                        </div>
                                    </Link>
                                </li>
                            ))}
                        </ol>
                        <Link
                            className="mt-3 flex items-center justify-center gap-2 border border-neutral-300 py-2 text-[15px] font-semibold dark:border-neutral-700"
                            href={popular ? '/search?sort=popular' : '/search'}
                        >
                            সব খবর <ArrowRight size={16} />
                        </Link>
                    </aside>
                </div>
            ) : (
                <div className="py-24 text-center text-xl">এখনো কোনো সংবাদ প্রকাশিত হয়নি।</div>
            )}
            {gridArticles.length > 0 && (
                <section>
                    <h2 className="section-title">আরও খবর</h2>
                    <div className="news-grid">
                        {gridArticles.map((article) => (
                            <ArticleCard key={article.id} article={article} />
                        ))}
                    </div>
                </section>
            )}
            {categorySections.map(({ category, articles }) => (
                <section key={category.id}>
                    <h2 className="section-title">
                        <Link className="flex items-center gap-1" href={'/category/' + category.slug}>
                            {category.name_bn}
                            <ChevronRight size={23} className="text-brand-red" />
                        </Link>
                    </h2>
                    <div className="news-grid">
                        {articles.map((article) => (
                            <ArticleCard key={article.id} article={article} />
                        ))}
                    </div>
                </section>
            ))}
        </PublicLayout>
    );
}
