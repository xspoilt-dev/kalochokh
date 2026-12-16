import { Link } from '@inertiajs/react';
import { toBanglaDigits } from '../lib/bangla';
import type { Article, Paginated } from '../types/news';
import { ArticleCard } from './ArticleCard';

export function StoryList({ articles }: { articles: Paginated<Article> }) {
    return (
        <>
            <div className="divide-y divide-neutral-200 dark:divide-neutral-700">
                {articles.data.map((item) => (
                    <ArticleCard key={item.id} article={item} variant="row" />
                ))}
                {!articles.data.length && <p className="py-16 text-center text-lg">কোনো সংবাদ পাওয়া যায়নি।</p>}
            </div>
            {articles.last_page > 1 && (
                <nav aria-label="পৃষ্ঠা" className="flex items-center justify-center gap-5 border-t py-6">
                    {articles.prev_page_url && <Link href={articles.prev_page_url}>← আগের পৃষ্ঠা</Link>}
                    <span>
                        {toBanglaDigits(articles.current_page)} / {toBanglaDigits(articles.last_page)}
                    </span>
                    {articles.next_page_url && <Link href={articles.next_page_url}>পরের পৃষ্ঠা →</Link>}
                </nav>
            )}
        </>
    );
}
