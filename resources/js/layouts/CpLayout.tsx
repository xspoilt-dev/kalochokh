import { Link, usePage } from '@inertiajs/react';
import {
    ArrowUpRight,
    CheckCircle2,
    FileText,
    Image,
    LayoutDashboard,
    LogOut,
    Menu,
    Settings,
    X,
    SquarePen,
    ScanText,
    ChevronDown,
    Tags,
    PanelsTopLeft,
    Rss,
    GalleryVerticalEnd,
    Users,
    Bot,
    Eraser,
} from 'lucide-react';
import { useState, type ReactNode } from 'react';
import { BrandLogo } from '../components/BrandLogo';
import type { SharedPageProps, ArticleStatus } from '../types/news';

export const statuses: Record<ArticleStatus, string> = {
    draft: 'Draft',
    pending_review: 'In review',
    scheduled: 'Scheduled',
    published: 'Published',
    archived: 'Archived',
};
export function useStaff() {
    const user = usePage<SharedPageProps>().props.auth?.user;
    return { user, editor: user?.role === 'editor' || user?.role === 'admin', admin: user?.role === 'admin' };
}
export function NewStory() {
    return (
        <Link href="/cp/articles/create" className="cp-primary">
            <SquarePen size={17} />
            New article
        </Link>
    );
}

export const imageCleanerUrl = '/cp/media?tool=cleaner';
export function isImageCleaner(url: string) {
    const [path, query] = url.split('?');
    return path === '/cp/media' && new URLSearchParams(query).get('tool') === 'cleaner';
}
export function CpLayout({ children, title, actions }: { children: ReactNode; title: string; actions?: ReactNode }) {
    const page = usePage<SharedPageProps>();
    const { user, editor, admin } = useStaff();
    const flash = page.flash as Record<string, unknown> | undefined;
    const toast = typeof flash?.toast === 'string' ? flash.toast : page.props.status;
    const [open, setOpen] = useState(false);
    const [path] = page.url.split('?');
    const groups = [
        {
            label: 'Editorial',
            items: [
                ['/cp/articles', editor ? 'All articles' : 'My articles', FileText, true],
                ['/cp/front-page', 'Homepage editor', PanelsTopLeft, editor],
                ['/cp/categories', 'Categories', Tags, editor],
            ],
        },
        {
            label: 'News gathering',
            items: [
                ['/cp/news-scrap', 'Import news', ScanText, editor],
                ['/cp/sources', 'News feeds', Rss, editor],
            ],
        },
        {
            label: 'Media',
            items: [
                ['/cp/media', 'Media library', Image, true],
                ['/cp/photo-cards', 'Photo cards', GalleryVerticalEnd, true],
                [imageCleanerUrl, 'Image cleaner', Eraser, true],
            ],
        },
        {
            label: 'Administration',
            items: [
                ['/cp/settings', 'Site settings', Settings, admin],
                ['/cp/users', 'Team and roles', Users, admin],
                ['/cp/llm-providers', 'AI providers', Bot, admin],
            ],
        },
    ] as const;
    const active = isImageCleaner(page.url)
        ? imageCleanerUrl
        : path.startsWith('/cp/articles/')
          ? '/cp/articles'
          : path;
    return (
        <div className="desk">
            <div className="flex items-center justify-between border-b border-neutral-300 bg-white px-4 py-2 lg:hidden dark:bg-neutral-900">
                <BrandLogo compact href="/cp" />
                <button
                    aria-label="Menu"
                    aria-controls="admin-menu"
                    aria-expanded={open}
                    onClick={() => setOpen(!open)}
                    className="tool"
                >
                    {open ? <X /> : <Menu />}
                </button>
            </div>
            <aside id="admin-menu" className={'desk-nav ' + (open ? 'flex' : 'hidden') + ' lg:flex'}>
                <div className="hidden py-4 pl-2 lg:block">
                    <BrandLogo compact href="/cp" />
                </div>
                <nav aria-label="Admin navigation">
                    <Link
                        href="/cp"
                        aria-current={active === '/cp' ? 'page' : undefined}
                        onClick={() => setOpen(false)}
                    >
                        <LayoutDashboard size={17} />
                        Dashboard
                    </Link>
                    {groups.map(({ label, items }) => {
                        const visible = items.filter(([, , , show]) => show);
                        if (!visible.length) return null;
                        return (
                            <details key={label} open className="desk-group">
                                <summary>
                                    {label}
                                    <ChevronDown size={14} aria-hidden="true" />
                                </summary>
                                {visible.map(([href, name, Icon]) => (
                                    <Link
                                        key={href}
                                        href={href}
                                        aria-current={active === href ? 'page' : undefined}
                                        onClick={() => setOpen(false)}
                                    >
                                        <Icon size={17} />
                                        {name}
                                    </Link>
                                ))}
                            </details>
                        );
                    })}
                </nav>
                <div className="mt-auto pt-4">
                    <Link href="/" className="flex items-center gap-3 p-3 text-sm hover:underline">
                        <ArrowUpRight size={17} />
                        View website
                    </Link>
                    <div className="mt-3 flex items-center justify-between gap-2 border-t border-neutral-200 px-3 pt-4 dark:border-neutral-700">
                        <div>
                            <strong className="text-sm">{user?.name}</strong>
                            <p className="text-xs text-neutral-500 capitalize">{user?.role}</p>
                        </div>
                        <Link
                            href="/cp/logout"
                            method="post"
                            as="button"
                            title="Sign out"
                            aria-label="Sign out"
                            className="tool"
                        >
                            <LogOut size={18} />
                        </Link>
                    </div>
                </div>
            </aside>
            <main className="min-w-0">
                <div className="mx-auto max-w-[1480px] p-4 sm:p-7 xl:p-9">
                    <header className="mb-6 flex flex-wrap items-center justify-between gap-3">
                        <h1 className="text-2xl font-bold sm:text-[28px]">{title}</h1>
                        {actions}
                    </header>

                    {toast && (
                        <div
                            role="status"
                            className="mb-5 flex items-center gap-2 border-l-4 border-emerald-500 bg-emerald-50 px-4 py-3 text-emerald-900"
                        >
                            <CheckCircle2 size={18} />
                            {toast}
                        </div>
                    )}
                    {children}
                </div>
            </main>
        </div>
    );
}
