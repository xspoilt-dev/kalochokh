import { X } from 'lucide-react';

type KeywordFields = {
    tags: string;
    title: string;
    summary: string;
    body: string;
    meta_title: string;
    meta_description: string;
};

function normalize(value: string) {
    return value.normalize('NFC').toLowerCase().replace(/\s+/g, ' ').trim();
}

export function ArticleKeywords({ article, onChange }: { article: KeywordFields; onChange: (value: string) => void }) {
    const seen = new Set<string>();
    const tags = article.tags
        .split(/[,،，]/)
        .map((tag) => tag.trim().replace(/^#+/, '').trim())
        .filter((tag) => {
            const key = normalize(tag);
            if (!key || seen.has(key)) return false;
            seen.add(key);
            return true;
        });
    const focus = tags[0];
    const title = article.meta_title.trim() || article.title;
    const description = article.meta_description.trim() || article.summary;
    const checks = [
        ['Headline', article.title],
        ['Search title', title],
        ['Description', description],
        ['Body', article.body.replace(/<[^>]*>/g, ' ').replace(/&nbsp;/g, ' ')],
    ];
    return (
        <div className="space-y-3">
            <label className="block text-sm font-semibold">
                Topic keywords
                <input
                    className="cp-input mt-1 block w-full font-normal"
                    value={article.tags}
                    onChange={(event) => onChange(event.target.value)}
                    placeholder="Separate topics and locations with commas"
                />
            </label>
            <p className="text-xs text-neutral-500">
                These appear as public tags. The first is your focus phrase. Select another to make it primary.
            </p>
            {focus && (
                <>
                    <div className="flex flex-wrap gap-2">
                        {tags.map((tag, i) => (
                            <span
                                key={tag}
                                className={
                                    i === 0
                                        ? 'inline-flex rounded-lg bg-red-50 text-red-800 dark:bg-red-950 dark:text-red-200'
                                        : 'inline-flex rounded-lg bg-neutral-100 dark:bg-neutral-800'
                                }
                            >
                                <button
                                    type="button"
                                    aria-pressed={i === 0}
                                    onClick={() => onChange([tag, ...tags.filter((t) => t !== tag)].join(', '))}
                                    className="px-3 py-2 text-sm font-medium"
                                >
                                    {tag}
                                </button>
                                <button
                                    type="button"
                                    aria-label={'Remove ' + tag}
                                    className="pr-2"
                                    onClick={() => onChange(tags.filter((t) => t !== tag).join(', '))}
                                >
                                    <X size={14} />
                                </button>
                            </span>
                        ))}
                    </div>
                    <div className="rounded-lg border border-neutral-200 p-3 text-sm dark:border-neutral-700">
                        <p className="font-semibold">Phrase check · {focus}</p>
                        <dl className="my-2 grid gap-1 sm:grid-cols-2 sm:gap-x-6">
                            {checks.map(([label, text]) => {
                                const found = normalize(text).includes(normalize(focus));
                                return (
                                    <div key={label} className="flex justify-between gap-2">
                                        <dt>{label}</dt>
                                        <dd
                                            className={
                                                found ? 'text-emerald-700 dark:text-emerald-400' : 'text-neutral-500'
                                            }
                                        >
                                            {found ? 'Found' : 'No match'}
                                        </dd>
                                    </div>
                                );
                            })}
                        </dl>
                        <p className="text-xs text-neutral-500">
                            Use the phrase only where it reads naturally. These checks do not predict rankings.
                        </p>
                    </div>
                </>
            )}
            <p className="text-xs text-neutral-500">
                Search title · {Array.from(title).length} characters &nbsp; Description ·{' '}
                {Array.from(description).length} characters
            </p>
        </div>
    );
}
