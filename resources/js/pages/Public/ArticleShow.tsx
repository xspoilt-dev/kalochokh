import { Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { ArticleCard, SaveButton } from '../../components/ArticleCard';
import {
    CheckIcon,
    ClockIcon,
    CopyIcon,
    EyeIcon,
    FacebookIcon,
    TelegramIcon,
    XSocialIcon,
} from '../../components/Icons';
import { PublicLayout } from '../../layouts/PublicLayout';
import { estimateReadingTimeBangla, formatBanglaDate, parseTldrPoints, toBanglaDigits } from '../../lib/bangla';
import type { Article } from '../../types/news';

export default function ArticleShow({
    article,
    relatedArticles,
    isPreview,
}: {
    article: Article;
    relatedArticles: Article[];
    isPreview: boolean;
}) {
    const [fontScale, setFontScale] = useState<'sm' | 'md' | 'lg'>('md');
    const [copied, setCopied] = useState(false);
    const [readProgress, setReadProgress] = useState(0);

    useEffect(() => {
        const handleScroll = () => {
            const doc = document.documentElement;
            const scrollable = doc.scrollHeight - window.innerHeight;
            if (scrollable <= 0) {
                setReadProgress(0);
                return;
            }
            const pct = Math.min(100, Math.max(0, (window.scrollY / scrollable) * 100));
            setReadProgress(pct);
        };
        window.addEventListener('scroll', handleScroll, { passive: true });
        return () => window.removeEventListener('scroll', handleScroll);
    }, []);

    const tldrPoints = parseTldrPoints(article.tldr_points);
    const isRichHtml = /<[a-z][\s\S]*>/i.test(article.body);
    const paragraphs = article.body
        .split(/\n{2,}/)
        .map((p) => p.trim())
        .filter(Boolean);
    const tagsList = (article.tags ?? '')
        .split(',')
        .map((t) => t.trim())
        .filter(Boolean);

    const bodySizeClass =
        fontScale === 'sm'
            ? 'text-[16px] leading-[1.8]'
            : fontScale === 'lg'
              ? 'text-[20px] leading-[1.95]'
              : 'text-[18px] leading-[1.88]';

    const copyLink = async () => {
        if (typeof window === 'undefined') {
            return;
        }
        try {
            await navigator.clipboard.writeText(window.location.href);
            setCopied(true);
            setTimeout(() => setCopied(false), 2000);
        } catch {
            // Clipboard may be unavailable in restricted contexts
        }
    };

    const shareUrl = typeof window !== 'undefined' ? encodeURIComponent(window.location.href) : '';
    const shareTitle = encodeURIComponent(article.title);

    return (
        <PublicLayout activeCategorySlug={article.category?.slug}>
            {/* Reading Progress Indicator */}
            <div className="fixed inset-x-0 top-0 z-50 h-0.5 bg-transparent">
                <div
                    className="h-full bg-[#E10600] transition-[width] duration-100"
                    style={{ width: `${readProgress}%` }}
                />
            </div>

            <article className="mx-auto max-w-3xl">
                {isPreview && (
                    <div className="mb-5 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-amber-300 bg-amber-50 px-4 py-3 text-sm text-amber-950 dark:border-amber-700/60 dark:bg-amber-950/40 dark:text-amber-200">
                        <span>প্রিভিউ মোড: এই সংবাদটি এখনো ওয়েবসাইটে প্রকাশিত হয়নি।</span>
                        <Link
                            href={`/cp/articles/${article.id}/edit`}
                            className="rounded-lg bg-amber-900 px-3 py-1 text-xs font-semibold text-white"
                        >
                            সম্পাদনা করুন
                        </Link>
                    </div>
                )}

                {/* Breadcrumb */}
                <div className="mb-4 flex flex-wrap items-center gap-2 text-xs font-medium text-neutral-500 dark:text-neutral-400">
                    <Link href="/" className="hover:text-[#E10600]">
                        প্রচ্ছদ
                    </Link>
                    <span>›</span>
                    {article.category && (
                        <Link
                            href={`/category/${article.category.slug}`}
                            className="font-semibold text-[#E10600] hover:underline"
                        >
                            {article.category.name_bn}
                        </Link>
                    )}
                    {article.is_breaking && (
                        <span className="ml-1 rounded bg-[#E10600] px-2 py-0.5 text-[11px] font-bold text-white">
                            ব্রেকিং
                        </span>
                    )}
                </div>

                {article.subtitle && <p className="mb-2 text-base font-semibold text-[#E10600]">{article.subtitle}</p>}

                <h1 className="font-serif text-3xl leading-snug font-bold text-neutral-950 sm:text-[42px] dark:text-white">
                    {article.title}
                </h1>

                <p className="mt-3 text-xl leading-relaxed text-neutral-600 dark:text-neutral-300">{article.summary}</p>

                {!isPreview && <SaveButton article={article} />}
                <div className="mt-5 flex flex-wrap items-center justify-between gap-4 border-y border-neutral-200 py-3.5 text-xs text-neutral-600 dark:border-neutral-800 dark:text-neutral-400">
                    <div className="flex flex-wrap items-center gap-3">
                        <span className="font-semibold text-neutral-900 dark:text-neutral-100">
                            {article.source_name ?? article.author?.name ?? 'কালোচোখ ডেস্ক'}
                        </span>
                        <span>•</span>
                        <span>{formatBanglaDate(article.published_at ?? article.created_at, true)}</span>
                        <span>•</span>
                        <span className="inline-flex items-center gap-1">
                            <ClockIcon />
                            {estimateReadingTimeBangla(article.body)}
                        </span>
                        <span>•</span>
                        <span className="inline-flex items-center gap-1">
                            <EyeIcon />
                            {toBanglaDigits(article.views_count)} বার পঠিত
                        </span>
                    </div>

                    <div className="flex items-center gap-2">
                        <div className="inline-flex items-center rounded-lg border border-neutral-200 bg-white p-0.5 dark:border-neutral-700 dark:bg-neutral-900">
                            <button
                                type="button"
                                onClick={() => setFontScale('sm')}
                                className={`rounded px-2 py-0.5 font-semibold ${
                                    fontScale === 'sm' ? 'bg-neutral-900 text-white dark:bg-white dark:text-black' : ''
                                }`}
                            >
                                অ-
                            </button>
                            <button
                                type="button"
                                onClick={() => setFontScale('md')}
                                className={`rounded px-2 py-0.5 font-semibold ${
                                    fontScale === 'md' ? 'bg-neutral-900 text-white dark:bg-white dark:text-black' : ''
                                }`}
                            >
                                অ
                            </button>
                            <button
                                type="button"
                                onClick={() => setFontScale('lg')}
                                className={`rounded px-2 py-0.5 font-semibold ${
                                    fontScale === 'lg' ? 'bg-neutral-900 text-white dark:bg-white dark:text-black' : ''
                                }`}
                            >
                                অ+
                            </button>
                        </div>

                        <button
                            type="button"
                            onClick={copyLink}
                            className="inline-flex items-center gap-1.5 rounded-lg border border-neutral-200 bg-white px-2.5 py-1 font-medium text-neutral-700 hover:border-[#E10600] hover:text-[#E10600] dark:border-neutral-700 dark:bg-neutral-900 dark:text-neutral-200"
                        >
                            {copied ? (
                                <>
                                    <CheckIcon className="h-3.5 w-3.5 text-emerald-600" />
                                    <span>কপি হয়েছে</span>
                                </>
                            ) : (
                                <>
                                    <CopyIcon />
                                    <span>লিংক কপি</span>
                                </>
                            )}
                        </button>
                    </div>
                </div>

                {/* Cover Image */}
                {article.cover_image_url && (
                    <figure className="mt-6 overflow-hidden rounded-none border border-neutral-200 bg-neutral-100 dark:border-neutral-800 dark:bg-neutral-900">
                        <img
                            src={article.cover_image_url}
                            alt={article.title}
                            className="max-h-[480px] w-full object-cover"
                        />
                        {article.cover_caption && (
                            <figcaption className="border-t border-neutral-200 bg-white px-4 py-2 text-xs text-neutral-500 dark:border-neutral-800 dark:bg-[#14161D] dark:text-neutral-400">
                                {article.cover_caption}
                            </figcaption>
                        )}
                    </figure>
                )}

                {/* TL;DR Box ("সংক্ষেপে") */}
                {tldrPoints.length > 0 && (
                    <div className="mt-6 rounded-xl border border-neutral-200 border-l-4 border-l-[#E10600] bg-white p-5 shadow-xs dark:border-neutral-800 dark:border-l-[#E10600] dark:bg-[#14161D]">
                        <h2 className="font-display text-sm font-bold tracking-wide text-[#E10600] uppercase">
                            সংক্ষেপে মূল তথ্য
                        </h2>
                        <ul className="mt-2.5 space-y-2 text-[15px] leading-relaxed text-neutral-800 dark:text-neutral-200">
                            {tldrPoints.map((point, idx) => (
                                <li key={idx} className="flex items-start gap-2.5">
                                    <span className="mt-2 h-1.5 w-1.5 shrink-0 rounded-full bg-[#E10600]" />
                                    <span>{point}</span>
                                </li>
                            ))}
                        </ul>
                    </div>
                )}

                {/* Article Body (Rich HTML or Legacy Paragraphs) */}
                {isRichHtml ? (
                    <div
                        className={`article-prose mt-7 font-serif text-neutral-800 dark:text-neutral-200 ${bodySizeClass}`}
                        dangerouslySetInnerHTML={{ __html: article.body }}
                    />
                ) : (
                    <div className={`mt-7 space-y-5 text-neutral-800 dark:text-neutral-200 ${bodySizeClass}`}>
                        {paragraphs.map((para, idx) => (
                            <p key={idx}>{para}</p>
                        ))}
                    </div>
                )}

                {/* Tags */}
                {tagsList.length > 0 && (
                    <div className="mt-8 flex flex-wrap items-center gap-2">
                        <span className="text-xs font-bold text-neutral-500">ট্যাগসমূহ:</span>
                        {tagsList.map((tag) => (
                            <Link
                                key={tag}
                                href={`/search?q=${encodeURIComponent(tag)}`}
                                className="rounded-full border border-neutral-200 bg-white px-3 py-1 text-xs font-medium text-neutral-700 transition-colors hover:border-[#E10600] hover:text-[#E10600] dark:border-neutral-800 dark:bg-[#14161D] dark:text-neutral-300"
                            >
                                #{tag}
                            </Link>
                        ))}
                    </div>
                )}

                {/* Share Strip with Brand Icons */}
                <div className="mt-10 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-neutral-200 bg-white p-4 dark:border-neutral-800 dark:bg-[#14161D]">
                    <span className="font-display text-sm font-bold text-neutral-800 dark:text-neutral-100">
                        সংবাদটি শেয়ার করুন:
                    </span>
                    <div className="flex flex-wrap items-center gap-2 text-xs font-semibold">
                        <a
                            href={`https://www.facebook.com/sharer/sharer.php?u=${shareUrl}`}
                            target="_blank"
                            rel="noreferrer"
                            className="inline-flex items-center gap-1.5 rounded-full bg-[#1877F2] px-3.5 py-1.5 text-white transition-opacity hover:opacity-90"
                        >
                            <FacebookIcon className="h-3.5 w-3.5" />
                            <span>ফেসবুক</span>
                        </a>
                        <a
                            href={`https://twitter.com/intent/tweet?url=${shareUrl}&text=${shareTitle}`}
                            target="_blank"
                            rel="noreferrer"
                            className="inline-flex items-center gap-1.5 rounded-full bg-neutral-900 px-3.5 py-1.5 text-white transition-opacity hover:opacity-90 dark:bg-white dark:text-neutral-900"
                        >
                            <XSocialIcon className="h-3.5 w-3.5" />
                            <span>এক্স</span>
                        </a>
                        <a
                            href={`https://t.me/share/url?url=${shareUrl}&text=${shareTitle}`}
                            target="_blank"
                            rel="noreferrer"
                            className="inline-flex items-center gap-1.5 rounded-full bg-[#229ED9] px-3.5 py-1.5 text-white transition-opacity hover:opacity-90"
                        >
                            <TelegramIcon className="h-3.5 w-3.5" />
                            <span>টেলিগ্রাম</span>
                        </a>
                    </div>
                </div>
            </article>

            {/* Related Stories */}
            {relatedArticles.length > 0 && (
                <section className="mx-auto mt-14 max-w-6xl border-t border-neutral-200 pt-8 dark:border-neutral-800">
                    <h2 className="mb-5 font-display text-xl font-bold text-neutral-950 dark:text-white">
                        এই বিভাগের আরও খবর
                    </h2>
                    <div className="grid gap-5 sm:grid-cols-2 lg:grid-cols-4">
                        {relatedArticles.map((item) => (
                            <ArticleCard key={item.id} article={item} />
                        ))}
                    </div>
                </section>
            )}
        </PublicLayout>
    );
}
