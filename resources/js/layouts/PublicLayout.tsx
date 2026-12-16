import { Form, Link, usePage } from '@inertiajs/react';
import { Bookmark, ChevronLeft, ChevronRight, Menu, Moon, Search, Sun, X, House, Rss } from 'lucide-react';
import { useEffect, useState, type ReactNode } from 'react';
import { articleUrl, useReadingList } from '../components/ArticleCard';
import { BrandLogo } from '../components/BrandLogo';
import { SocialLinks } from '../components/SocialLinks';
import { formatBanglaFullDate, toBanglaDigits } from '../lib/bangla';
import type { SharedPageProps } from '../types/news';

export function PublicLayout({ children, activeCategorySlug }: { children: ReactNode; activeCategorySlug?: string }) {
    const { props, url } = usePage<SharedPageProps>();
    const { navCategories: categories = [], breakingNews: news = [], siteSettings: settings = {} } = props;
    let footerLinks: { label: string; url: string }[] = [];
    try {
        const parsed: unknown = JSON.parse(settings.footer_links || '[]');
        if (Array.isArray(parsed))
            footerLinks = parsed.filter(
                (l) =>
                    typeof l?.label === 'string' &&
                    typeof l?.url === 'string' &&
                    (l.url.startsWith('https://') || (l.url.startsWith('/') && !l.url.startsWith('//'))),
            );
    } catch {
        /* Empty configuration */
    }
    const [dark, setDark] = useState(false);
    const [panel, setPanel] = useState('');
    const [index, setIndex] = useState(0);
    const { items, toggle, error } = useReadingList();
    useEffect(() => {
        setDark(document.documentElement.classList.contains('dark'));
        const close = (e: KeyboardEvent) => {
            if (e.key === 'Escape') setPanel('');
        };
        window.addEventListener('keydown', close);
        return () => window.removeEventListener('keydown', close);
    }, []);
    function theme() {
        document.documentElement.classList.toggle('dark', !dark);
        setDark(!dark);
        localStorage.setItem('kalochokh_theme', dark ? 'light' : 'dark');
    }
    function button(name: string, label: string, icon: ReactNode) {
        return (
            <button
                type="button"
                aria-label={label}
                title={label}
                aria-expanded={panel === name}
                className="tool"
                onClick={() => setPanel(panel === name ? '' : name)}
            >
                {panel === name ? <X size={21} /> : icon}
            </button>
        );
    }
    const current = news.length ? news[index % news.length] : null;
    const links = categories.map((c) => (
        <Link key={c.id} href={'/category/' + c.slug} aria-current={c.slug === activeCategorySlug ? 'page' : undefined}>
            {c.name_bn}
        </Link>
    ));
    return (
        <div className="paper min-h-screen">
            <a className="sr-only focus:not-sr-only" href="#content">
                মূল সংবাদে যান
            </a>
            <header className="edition">
                <div className="flex items-center justify-between border-b border-neutral-200 py-1.5 text-[13px] text-neutral-600 sm:text-sm dark:border-neutral-700 dark:text-neutral-300">
                    <span>ঢাকা, {formatBanglaFullDate()}</span>
                    <span className="hidden md:block">{settings.portal_tagline}</span>
                    <div className="flex items-center gap-4">
                        <div className="hidden sm:block">
                            <SocialLinks variant="icon" />
                        </div>
                        <button
                            onClick={theme}
                            title="থিম পরিবর্তন"
                            aria-label="থিম পরিবর্তন"
                            className="p-1 hover:text-brand-red"
                        >
                            {dark ? <Sun size={17} /> : <Moon size={17} />}
                        </button>
                    </div>
                </div>
                <div className="grid grid-cols-[1fr_auto_1fr] items-center py-3 sm:py-4">
                    <div className="-ml-2 flex items-center gap-2">
                        {button('menu', 'সব বিভাগ', <Menu size={24} />)}
                        <span className="hidden h-5 border-l border-neutral-300 sm:inline" />
                        <div className="hidden sm:block">{button('search', 'খুঁজুন', <Search size={21} />)}</div>
                    </div>
                    <BrandLogo tagline={settings.portal_tagline} />
                    <div className="-mr-2 flex items-center justify-end gap-2">
                        {button(
                            'saved',
                            'পরে পড়ুন',
                            <>
                                <Bookmark size={20} />
                                <span className="hidden text-[15px] font-medium sm:block">
                                    পরে পড়ুন{items.length > 0 ? ' (' + toBanglaDigits(items.length) + ')' : ''}
                                </span>
                            </>,
                        )}
                        <div className="sm:hidden">{button('search', 'খুঁজুন', <Search size={20} />)}</div>
                    </div>
                </div>
                {panel && (
                    <section className="border-t border-neutral-200 py-5 dark:border-neutral-700">
                        {panel === 'menu' && (
                            <div className="grid grid-cols-2 gap-4 font-semibold sm:grid-cols-5">
                                <Link href="/">প্রচ্ছদ</Link>
                                <Link href="/search">সর্বশেষ</Link>
                                {links}
                            </div>
                        )}
                        {panel === 'search' && (
                            <Form action="/search" method="get" className="mx-auto flex max-w-2xl gap-2">
                                <input
                                    autoFocus
                                    type="search"
                                    name="q"
                                    aria-label="খবর খুঁজুন"
                                    placeholder="খবর বা বিষয় লিখুন"
                                    className="min-w-0 flex-1 border border-neutral-400 px-3"
                                />
                                <button className="bg-brand-red px-5 py-2 text-white">খুঁজুন</button>
                            </Form>
                        )}
                        {panel === 'saved' && (
                            <div className="mx-auto max-w-2xl">
                                <h2 className="mb-3 text-xl font-bold">পরে পড়ুন</h2>
                                {error
                                    ? 'এই ব্রাউজারে সংরক্ষণ করা যাচ্ছে না।'
                                    : !items.length
                                      ? 'পরে পড়ার জন্য সংবাদ সংরক্ষণ করলে এই ব্রাউজারে দেখা যাবে।'
                                      : items.map((item) => (
                                            <div
                                                key={item.id}
                                                className="flex items-center justify-between gap-4 border-t border-neutral-300 py-2"
                                            >
                                                <Link href={articleUrl(item)}>{item.title}</Link>
                                                <button
                                                    aria-label="তালিকা থেকে সরান"
                                                    onClick={() => toggle(item)}
                                                    className="tool"
                                                >
                                                    <X size={18} />
                                                </button>
                                            </div>
                                        ))}
                            </div>
                        )}
                    </section>
                )}
            </header>
            <nav className="edition" aria-label="প্রধান বিভাগ">
                <div className="sections no-scrollbar">
                    <Link href="/" aria-label="প্রচ্ছদ" aria-current={url === '/' ? 'page' : undefined}>
                        <House size={20} strokeWidth={2.5} />
                    </Link>
                    <Link href="/search" aria-current={url.startsWith('/search') ? 'page' : undefined}>
                        সর্বশেষ
                    </Link>
                    {links}
                </div>
            </nav>
            {current && (
                <div className="edition">
                    <div className="bulletin">
                        <strong>ব্রেকিং</strong>
                        <Link href={articleUrl(current)} className="flex-1 truncate">
                            {current.title}
                        </Link>
                        {news.length > 1 && (
                            <div className="flex">
                                <button
                                    aria-label="আগের খবর"
                                    onClick={() => setIndex((index + news.length - 1) % news.length)}
                                >
                                    <ChevronLeft size={17} />
                                </button>
                                <button aria-label="পরের খবর" onClick={() => setIndex((index + 1) % news.length)}>
                                    <ChevronRight size={17} />
                                </button>
                            </div>
                        )}
                    </div>
                </div>
            )}
            <main id="content" className="edition py-5 md:py-7">
                {children}
            </main>
            <footer className="edition mt-12">
                <div className="grid gap-8 border-t-2 py-8 sm:grid-cols-3">
                    <div>
                        <BrandLogo compact />
                        <p className="mt-3 text-sm leading-relaxed text-neutral-600 dark:text-neutral-400">
                            {settings.footer_about}
                        </p>
                    </div>
                    <div>
                        <div className="grid grid-cols-2 gap-3">{links}</div>
                        <div className="mt-4 flex flex-col gap-1 text-sm">
                            {settings.contact_email && (
                                <a href={'mailto:' + settings.contact_email}>{settings.contact_email}</a>
                            )}
                            {settings.contact_phone && <span>{settings.contact_phone}</span>}
                            {settings.office_address && <span>{settings.office_address}</span>}
                            {footerLinks.map((l, i) => (
                                <a key={i} href={l.url}>
                                    {l.label}
                                </a>
                            ))}
                        </div>
                    </div>
                    <div>
                        <SocialLinks variant="icon" />
                        <div className="mt-4 flex gap-5 text-sm">
                            <a href="/rss.xml" className="flex items-center gap-2">
                                <Rss size={16} />
                                আরএসএস
                            </a>
                            <a href="/sitemap.xml">সাইটম্যাপ</a>
                        </div>
                    </div>
                </div>
                <div className="border-t border-neutral-300 py-4 text-sm">
                    {settings.copyright_notice ||
                        '© ' +
                            toBanglaDigits(new Date().getFullYear()) +
                            ' ' +
                            (settings.portal_name || 'কালোচোখ') +
                            ' · সর্বস্বত্ব সংরক্ষিত'}
                </div>
            </footer>
        </div>
    );
}
