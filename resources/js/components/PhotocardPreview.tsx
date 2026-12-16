import { formatBanglaFullDate } from '../lib/bangla';

export function PhotocardPreview({
    title,
    categoryName,
    coverImageUrl,
    isBreaking,
}: {
    title: string;
    categoryName: string;
    coverImageUrl: string | null;
    isBreaking: boolean;
}) {
    const today = formatBanglaFullDate();

    return (
        <div className="overflow-hidden rounded-xl border border-neutral-200 bg-[#0B0C10] text-white shadow-md dark:border-neutral-700">
            <div className="relative aspect-4/3 w-full overflow-hidden bg-neutral-900">
                {coverImageUrl ? (
                    <img src={coverImageUrl} alt={title} className="h-full w-full object-cover opacity-85" />
                ) : (
                    <div className="flex h-full w-full items-center justify-center bg-linear-to-br from-neutral-900 via-neutral-800 to-[#E10600]/40">
                        <span className="text-xs text-neutral-400">Add a cover image to preview it here</span>
                    </div>
                )}
                <div className="absolute inset-0 bg-linear-to-t from-[#0B0C10] via-[#0B0C10]/35 to-transparent" />
                <div className="absolute top-3 left-3 flex items-center gap-2">
                    <span className="rounded bg-[#E10600] px-2 py-0.5 text-[11px] font-bold text-white">
                        {isBreaking ? 'Breaking news' : categoryName || 'Latest'}
                    </span>
                </div>
                <div className="absolute top-3 right-3 rounded-md bg-white/95 p-1 shadow-sm">
                    <img src="/images/kalochokh-mark.png" alt="কালোচোখ" className="h-6 w-6 object-contain" />
                </div>
            </div>

            <div className="border-t-2 border-[#E10600] bg-[#0B0C10] px-4 pt-3 pb-3.5">
                <h4 className="line-clamp-3 font-display text-base leading-snug font-bold text-white">
                    {title.trim() || 'Your headline will appear here'}
                </h4>
                <div className="mt-3 flex items-center justify-between border-t border-white/10 pt-2 text-[10px] text-neutral-400">
                    <span>{today}</span>
                    <span className="font-semibold text-white">kalochokh.com • সত্যের পাশে, সবসময়</span>
                </div>
            </div>
        </div>
    );
}
