import { Link, usePage } from '@inertiajs/react';
import {
    ArrowUpRight,
    CalendarClock,
    CheckCircle2,
    FileText,
    Folder,
    Image,
    LayoutDashboard,
    LogOut,
    Menu,
    Newspaper,
    Radio,
    Settings,
    Users,
    X,
    SquarePen,
    ClipboardList,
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
export function CpLayout({
    children,
    title,
    pendingCount = 0,
    actions,
}: {
    children: ReactNode;
    title: string;
    pendingCount?: number;
    actions?: ReactNode;
}) {
    const page = usePage<SharedPageProps>();
    const { user, editor, admin } = useStaff();
    const flash = page.flash as Record<string, unknown> | undefined;
    const toast = typeof flash?.toast === 'string' ? flash.toast : page.props.status;
    const [open, setOpen] = useState(false);
    const [path, params] = page.url.split('?');
    const status = new URLSearchParams(params).get('status');
    const nav = [
        ['/cp', 'Dashboard', LayoutDashboard, true],
        ['/cp/articles', editor ? 'All articles' : 'My articles', FileText, true],
        ['/cp/articles?status=pending_review', 'Review queue', ClipboardList, true],
        ['/cp/articles?status=scheduled', 'Publishing schedule', CalendarClock, editor],
        ['/cp/front-page', 'Homepage editor', Newspaper, editor],
        ['/cp/media', 'Media library', Image, true],
        ['/cp/categories', 'Categories', Folder, editor],
        ['/cp/sources', 'News feeds', Radio, editor],
        ['/cp/users', 'Editorial team', Users, admin],
        ['/cp/settings', 'Settings', Settings, admin],
    ] as const;
    const active = path.startsWith('/cp/articles')
        ? '/cp/articles' + (status === 'pending_review' || status === 'scheduled' ? '?status=' + status : '')
        : path;
    return (
        <div className="desk">
            <div className="flex items-center justify-between border-b border-neutral-300 bg-white px-4 py-2 lg:hidden dark:bg-neutral-900">
                <BrandLogo compact href="/cp" />
                <button aria-label="Menu" aria-expanded={open} onClick={() => setOpen(!open)} className="tool">
                    {open ? <X /> : <Menu />}
                </button>
            </div>
            <aside className={'desk-nav ' + (open ? 'flex' : 'hidden') + ' lg:flex'}>
                <div className="hidden py-6 pl-2 lg:block">
                    <BrandLogo compact href="/cp" />
                </div>
                <nav>
                    {nav.map(
                        ([href, label, Icon, show]) =>
                            show && (
                                <Link key={href} href={href} aria-current={active === href ? 'page' : undefined}>
                                    <Icon size={18} />
                                    {label}
                                    {href.includes('pending_review') && pendingCount > 0 && (
                                        <span className="ml-auto">{pendingCount}</span>
                                    )}
                                </Link>
                            ),
                    )}
                </nav>
                <div className="mt-auto pt-8">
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
