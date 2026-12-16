import { Link } from '@inertiajs/react';

import { BrandLogo } from '../components/BrandLogo';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    const banglaMessage =
        error.status === 404
            ? 'দুঃখিত, আপনি যে সংবাদ বা পাতাটি খুঁজছেন তা পাওয়া যায়নি।'
            : error.status === 403
              ? 'এই পাতায় প্রবেশের অনুমতি আপনার নেই।'
              : error.message;

    return (
        <div className="flex min-h-screen flex-col items-center justify-center bg-[#FAF9F6] px-6 text-[#111216] dark:bg-[#0B0C10] dark:text-white">
            <BrandLogo />
            <div className="mt-8 max-w-md rounded-2xl border border-neutral-200 bg-white p-8 text-center shadow-xs dark:border-neutral-800 dark:bg-[#14161D]">
                <span className="inline-block rounded-full bg-[#E10600]/10 px-3 py-1 font-display text-lg font-bold text-[#E10600]">
                    {error.status}
                </span>
                <p className="mt-4 font-display text-lg font-bold">{banglaMessage}</p>
                <Link
                    href="/"
                    className="mt-6 inline-block rounded-xl bg-[#0D0E12] px-5 py-2.5 text-xs font-bold text-white hover:bg-[#E10600] dark:bg-white dark:text-black dark:hover:bg-[#E10600] dark:hover:text-white"
                >
                    প্রচ্ছদে ফিরে যান
                </Link>
            </div>
        </div>
    );
}
