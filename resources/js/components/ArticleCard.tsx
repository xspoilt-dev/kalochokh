import { Link } from '@inertiajs/react';
import { Bookmark, Clock3 } from 'lucide-react';
import { useEffect, useState } from 'react';
import { formatRelativeBanglaTime } from '../lib/bangla';
import type { Article } from '../types/news';

export function articleUrl(article: Pick<Article, 'id' | 'slug'>): string {
    return `/news/${article.id}/${encodeURIComponent(article.slug)}`;
}

export function Cover({
    article,
    className = '',
    priority = false,
}: {
    article: Article;
    className?: string;
    priority?: boolean;
}) {
    const [failed, setFailed] = useState('');
    if (!article.cover_image_url || article.cover_image_url === failed) return null;
    return (
        <img
            src={article.cover_image_url}
            alt={article.cover_caption || ''}
            onError={(e) => setFailed(e.currentTarget.getAttribute('src') || '')}
            className={'block w-full object-cover bg-neutral-100 dark:bg-neutral-800 ' + className}
            loading={priority ? 'eager' : 'lazy'}
            fetchPriority={priority ? 'high' : 'auto'}
        />
    );
}

type SavedStory = Pick<Article, 'id' | 'slug' | 'title'>;
export function useReadingList() {
    const [items, setItems] = useState<SavedStory[]>([]);
    const [error, setError] = useState(false);
    useEffect(() => {
        const sync = () => {
            try {
                setItems(JSON.parse(localStorage.getItem('kalochokh_saved') || '[]') as SavedStory[]);
            } catch {
                setError(true);
            }
        };
        sync();
        window.addEventListener('storage', sync);
        window.addEventListener('reading-list', sync);
        return () => {
            window.removeEventListener('storage', sync);
            window.removeEventListener('reading-list', sync);
        };
    }, []);
    function toggle({ id, title, slug }: SavedStory) {
        const next = items.some((item) => item.id === id)
            ? items.filter((item) => item.id !== id)
            : [{ id, title, slug }, ...items];
        try {
            localStorage.setItem('kalochokh_saved', JSON.stringify(next));
            window.dispatchEvent(new Event('reading-list'));
        } catch {
            setError(true);
        }
    }
    return { items, toggle, error };
}

export function SaveButton({ article }: { article: Article }) {
    const { items, toggle, error } = useReadingList();
    const saved = items.some((item) => item.id === article.id);
    return (
        <button
            type="button"
            className="inline-flex items-center gap-1.5 py-2 text-sm hover:text-brand-red"
            onClick={() => toggle(article)}
            aria-pressed={saved}
            title={saved ? 'তালিকা থেকে সরান' : 'পরে পড়ুন'}
        >
            <Bookmark size={17} fill={saved ? 'currentColor' : 'none'} />
            {error ? 'সংরক্ষণ করা যায়নি' : saved ? 'সংরক্ষিত' : 'পরে পড়ুন'}
        </button>
    );
}

export function ArticleCard({
    article,
    variant = 'standard',
}: {
    article: Article;
    variant?: 'standard' | 'lead' | 'row' | 'side';
}) {
    const lead = variant === 'lead';
    const row = variant === 'row';
    return (
        <article className={'story ' + variant}>
            <Link className="group block" href={articleUrl(article)}>
                <Cover
                    article={article}
                    priority={lead}
                    className={lead ? 'aspect-[1.78]' : row ? 'aspect-[1.6]' : 'aspect-[1.7]'}
                />
                <div className="story-text">
                    <div className="kicker">
                        {article.category?.name_bn}
                        {lead && article.subtitle && (
                            <span className="font-medium text-neutral-600 dark:text-neutral-300">
                                {' '}
                                / {article.subtitle}
                            </span>
                        )}
                    </div>
                    {lead ? <h1>{article.title}</h1> : <h2>{article.title}</h2>}
                    {(lead || row || !article.cover_image_url) && (
                        <p className="mt-2 line-clamp-3 text-[17px] leading-relaxed text-neutral-600 dark:text-neutral-300">
                            {article.summary}
                        </p>
                    )}
                </div>
            </Link>
            {(lead || row) && (
                <div className="mt-2 flex flex-wrap items-center gap-x-4 text-sm text-neutral-500 dark:text-neutral-400">
                    {lead && <span>{article.source_name || 'কালোচোখ ডেস্ক'}</span>}
                    <span className="flex items-center gap-1.5">
                        <Clock3 size={14} />
                        {formatRelativeBanglaTime(article.published_at)}
                    </span>
                    <SaveButton article={article} />
                </div>
            )}
        </article>
    );
}
