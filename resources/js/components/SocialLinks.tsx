import { usePage } from '@inertiajs/react';

import type { SharedPageProps } from '../types/news';
import { FacebookIcon, InstagramIcon, TelegramIcon, XSocialIcon } from './Icons';

export function SocialLinks({ compact = false, variant = 'pill' }: { compact?: boolean; variant?: 'pill' | 'icon' }) {
    const { props } = usePage<SharedPageProps>();
    const settings = props.siteSettings ?? {};

    const channels = [
        {
            name: 'Facebook',
            label: 'ফেসবুক',
            href: settings.facebook_url || 'https://facebook.com',
            Icon: FacebookIcon,
            color: 'hover:bg-[#1877F2] hover:text-white hover:border-[#1877F2]',
        },
        {
            name: 'Instagram',
            label: 'ইনস্টাগ্রাম',
            href: settings.instagram_url || 'https://instagram.com',
            Icon: InstagramIcon,
            color: 'hover:bg-[#E4405F] hover:text-white hover:border-[#E4405F]',
        },
        {
            name: 'X',
            label: 'এক্স',
            href: settings.x_url || 'https://x.com',
            Icon: XSocialIcon,
            color: 'hover:bg-neutral-900 hover:text-white hover:border-neutral-900 dark:hover:bg-white dark:hover:text-neutral-900',
        },
        {
            name: 'Telegram',
            label: 'টেলিগ্রাম',
            href: settings.telegram_url || 'https://t.me',
            Icon: TelegramIcon,
            color: 'hover:bg-[#229ED9] hover:text-white hover:border-[#229ED9]',
        },
    ];

    if (variant === 'icon') {
        return (
            <div className="flex items-center gap-1.5">
                {channels.map(({ name, label, href, Icon, color }) => (
                    <a
                        key={name}
                        href={href}
                        target="_blank"
                        rel="noreferrer"
                        aria-label={label}
                        title={label}
                        className={`inline-flex h-8 w-8 items-center justify-center rounded-full border border-neutral-200 bg-white text-neutral-700 transition-colors dark:border-neutral-800 dark:bg-neutral-900 dark:text-neutral-300 ${color}`}
                    >
                        <Icon className="h-3.5 w-3.5" />
                    </a>
                ))}
            </div>
        );
    }

    return (
        <div className="flex flex-wrap items-center gap-2">
            {channels.map(({ name, label, href, Icon, color }) => (
                <a
                    key={name}
                    href={href}
                    target="_blank"
                    rel="noreferrer"
                    aria-label={label}
                    className={`inline-flex items-center gap-1.5 rounded-full border border-neutral-200 bg-white px-3 py-1.5 text-xs font-semibold text-neutral-700 transition-colors dark:border-neutral-800 dark:bg-neutral-900 dark:text-neutral-200 ${color}`}
                >
                    <Icon className="h-3.5 w-3.5" />
                    {!compact && <span>{label}</span>}
                </a>
            ))}
        </div>
    );
}
