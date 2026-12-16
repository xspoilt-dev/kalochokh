import { Link } from '@inertiajs/react';

export function BrandLogo({
    compact = false,
    href = '/',
    tagline,
    className = '',
}: {
    compact?: boolean;
    href?: string;
    tagline?: string;
    className?: string;
}) {
    return (
        <Link href={href} className={'inline-flex flex-col items-center ' + className} title={tagline}>
            <img
                src="/images/kalochokh-logo-full.png"
                width="1024"
                height="320"
                alt="কালোচোখ"
                className={(compact ? 'w-36' : 'w-44 sm:w-64') + ' h-auto dark:invert dark:hue-rotate-180'}
            />
        </Link>
    );
}
