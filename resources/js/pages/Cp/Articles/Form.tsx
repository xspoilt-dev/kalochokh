import { Link, router, useForm } from '@inertiajs/react';
import { Eye } from 'lucide-react';
import { type ChangeEvent, type FormEvent, useState, useEffect, useRef } from 'react';

import { articleUrl } from '../../../components/ArticleCard';
import { useDialogs } from '../../../components/Dialogs';
import { PhotocardPreview } from '../../../components/PhotocardPreview';
import { ArticleAssistant } from '../../../components/ArticleAssistant';
import { ArticleKeywords } from '../../../components/ArticleKeywords';
import { RichTextEditor } from '../../../components/RichTextEditor';
import { CpLayout, useStaff } from '../../../layouts/CpLayout';
import { parseTldrPoints } from '../../../lib/bangla';
import type { Article, ArticleStatus, Category, MediaAsset, SocialDispatch, StaffUser } from '../../../types/news';

function getXsrfToken(): string {
    if (typeof document === 'undefined') {
        return '';
    }
    const match = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/);
    return match ? decodeURIComponent(match[1]) : '';
}

function toDatetimeLocal(iso: string | null | undefined): string {
    if (!iso) {
        return '';
    }
    const d = new Date(iso);
    if (Number.isNaN(d.getTime())) {
        return '';
    }
    return d.toLocaleString('sv-SE', { timeZone: 'Asia/Dhaka' }).replace(' ', 'T').slice(0, 16);
}

export default function ArticleForm({
    categories,
    authors,
    mediaAssets,
    article,
    dispatches,
    providers = [],
}: {
    categories: Category[];
    authors: StaffUser[];
    mediaAssets: MediaAsset[];
    article: Article | null;
    dispatches: SocialDispatch[];
    providers?: { id: number; name: string; max_tokens: number }[];
}) {
    const { editor, user } = useStaff();
    const dialogs = useDialogs();
    const isEditing = article !== null;
    const initialBullets = parseTldrPoints(article?.tldr_points);
    const [bullets, setBullets] = useState<string[]>(initialBullets.length > 0 ? initialBullets : ['', '', '']);
    const [uploading, setUploading] = useState(false);
    const [uploadError, setUploadError] = useState<string | null>(null);
    const [mediaPickerOpen, setMediaPickerOpen] = useState(false);
    const [briefProvider, setBriefProvider] = useState(providers[0] ? String(providers[0].id) : '');
    const [brief, setBrief] = useState('');
    const [briefError, setBriefError] = useState('');
    const [briefLoading, setBriefLoading] = useState(false);
    const [draftNotes, setDraftNotes] = useState('');
    const [draftLoading, setDraftLoading] = useState(false);
    const [draftError, setDraftError] = useState('');

    const form = useForm({
        category_id: article?.category_id ?? categories[0]?.id ?? 1,
        author_id: (article?.author_id ?? user?.id ?? null) as number | null,
        title: article?.title ?? '',
        subtitle: article?.subtitle ?? '',
        slug: article?.slug ?? '',
        summary: article?.summary ?? '',
        tldr_points: article?.tldr_points ?? '',
        body: article?.body ?? '',
        cover_image_url: article?.cover_image_url ?? '',
        cover_caption: article?.cover_caption ?? '',
        source_name: article?.source_name ?? 'কালোচোখ ডেস্ক',
        tags: article?.tags ?? '',
        meta_title: article?.meta_title ?? '',
        meta_description: article?.meta_description ?? '',
        status: (article?.status ?? 'draft') as ArticleStatus,
        scheduled_at: toDatetimeLocal(article?.scheduled_at),
        is_breaking: article?.is_breaking ?? false,
        is_featured: article?.is_featured ?? false,
        is_ai_assisted: article?.is_ai_assisted ?? false,
        publish_web:
            !article ||
            article.publish_web ||
            (article.status === 'pending_review' && !!article.source_url && !article.author_id) ||
            (article.status !== 'published' &&
                !article.publish_telegram &&
                !article.publish_facebook &&
                !article.publish_instagram &&
                !article.publish_x),
        publish_telegram: article?.publish_telegram ?? false,
        publish_facebook: article?.publish_facebook ?? false,
        publish_instagram: article?.publish_instagram ?? false,
        publish_x: article?.publish_x ?? false,
        social_caption: article?.social_caption ?? '',
    });

    const recoveryKey = 'news-draft-' + user?.id + '-' + (article?.id ?? 'new');
    const [recoverable, setRecoverable] = useState<boolean | null>(null);
    const [restored, setRestored] = useState(false);
    const [backup, setBackup] = useState('');
    useEffect(() => {
        try {
            setRecoverable(Boolean(sessionStorage.getItem(recoveryKey)));
        } catch {
            setRecoverable(false);
            setBackup('Draft recovery is unavailable in this tab.');
        }
    }, [recoveryKey]);
    useEffect(() => {
        if (recoverable !== false || form.processing) return;
        const changed =
            form.isDirty ||
            JSON.stringify(bullets.map((b) => b.trim()).filter(Boolean)) !== JSON.stringify(initialBullets);
        try {
            if (!changed) {
                sessionStorage.removeItem(recoveryKey);
                setBackup('');
                return;
            }
            sessionStorage.setItem(recoveryKey, JSON.stringify({ data: form.data, bullets }));
            setBackup('Backup saved in this tab');
        } catch {
            setBackup('Backup failed. Save your changes now.');
        }
    }, [form.data, bullets, form.isDirty, form.processing, recoverable, recoveryKey, article?.tldr_points]);
    function recover() {
        try {
            const saved = JSON.parse(sessionStorage.getItem(recoveryKey) ?? 'null') as {
                data: typeof form.data;
                bullets: string[];
            };
            form.setData({ ...saved.data, status: form.data.status, scheduled_at: form.data.scheduled_at });
            setBullets(saved.bullets);
            setRestored(true);
        } catch {
            setBackup('Could not restore your draft.');
        }
        setRecoverable(false);
    }
    const actionLabel = {
        published: article?.status === 'published' ? 'Save changes' : 'Publish',
        draft: 'Save draft',
        pending_review: 'Submit for review',
        scheduled: 'Schedule',
        archived: 'Archive',
    }[form.data.status];

    const selectedCategory = categories.find((c) => c.id === Number(form.data.category_id));

    const submitWithStatus = async (targetStatus: ArticleStatus) => {
        if (
            ['published', 'scheduled'].includes(targetStatus) &&
            !(article?.status === 'published' && targetStatus === 'published' && !article.publish_web) &&
            !form.data.publish_web &&
            !form.data.publish_telegram &&
            !form.data.publish_facebook &&
            !form.data.publish_instagram &&
            !form.data.publish_x
        ) {
            form.setError('publish_web', 'Choose Website or a social channel before publishing.');
            return;
        }
        if (
            targetStatus === 'published' &&
            article?.status !== 'published' &&
            !(await dialogs.confirm({
                title: 'Publish article?',
                description: form.data.publish_web
                    ? 'Publish on the website and share on any selected social channels.'
                    : 'Share on social channels only. This article will stay off the website.',
                confirmLabel: 'Publish',
            }))
        )
            return;
        if (
            article?.status === 'published' &&
            targetStatus !== 'published' &&
            !(await dialogs.confirm({
                title: 'Unpublish article?',
                description: 'The article will be removed from the public site.',
                confirmLabel: 'Unpublish',
                tone: 'danger',
            }))
        )
            return;
        const cleanedBullets = bullets.map((b) => b.trim()).filter(Boolean);
        const tldrJson = cleanedBullets.length > 0 ? JSON.stringify(cleanedBullets) : '';

        form.transform((data) => ({
            ...data,
            status: targetStatus,
            tldr_points: tldrJson || null,
            subtitle: data.subtitle.trim() || null,
            slug: data.slug.trim() || null,
            cover_image_url: data.cover_image_url.trim() || null,
            cover_caption: data.cover_caption.trim() || null,
            source_name: data.source_name.trim() || null,
            tags: data.tags.trim() || null,
            meta_title: data.meta_title.trim() || null,
            meta_description: data.meta_description.trim() || null,
            scheduled_at: targetStatus === 'scheduled' && data.scheduled_at ? data.scheduled_at : null,
            social_caption: data.social_caption.trim() || null,
        }));

        const options = {
            preserveState: 'errors' as const,
            onSuccess: () => {
                try {
                    sessionStorage.removeItem(recoveryKey);
                } catch {
                    return;
                }
            },
        };
        if (isEditing && article) {
            form.put(`/cp/articles/${article.id}`, options);
        } else {
            form.post('/cp/articles', options);
        }
    };

    const handleSubmit = (e: FormEvent) => {
        e.preventDefault();
        if (recoverable || form.processing || draftLoading || uploading) return;
        void submitWithStatus(form.data.status);
    };

    const cover = form.data.cover_image_url.trim();
    const localCover =
        /^(?:https?:\/\/[^/]+)?\/storage\//i.test(cover) &&
        (cover.startsWith('/') || (typeof window !== 'undefined' && cover.startsWith(window.location.origin + '/')));
    async function copySourceImage() {
        if (!article || uploading) return;
        setUploading(true);
        setUploadError(null);
        try {
            const response = await fetch('/cp/articles/' + article.id + '/source-image', {
                method: 'POST',
                headers: { Accept: 'application/json', 'X-XSRF-TOKEN': getXsrfToken() },
            });
            if (!response.ok) throw new Error('Unable to save this image to Media.');
            const result = (await response.json()) as { url?: string; error?: string };
            const url = result.url;
            if (!url) throw new Error(result.error ?? 'No image was saved.');
            form.setData((data) => (data.cover_image_url.trim() === cover ? { ...data, cover_image_url: url } : data));
        } catch (error) {
            setUploadError(error instanceof Error ? error.message : 'Image import failed.');
        } finally {
            setUploading(false);
        }
    }

    const handleFileUpload = async (e: ChangeEvent<HTMLInputElement>) => {
        const file = e.target.files?.[0];
        if (!file) {
            return;
        }
        setUploading(true);
        setUploadError(null);
        try {
            const payload = new FormData();
            payload.append('image', file);
            const res = await fetch('/cp/uploads', {
                method: 'POST',
                headers: {
                    'X-XSRF-TOKEN': getXsrfToken(),
                    Accept: 'application/json',
                },
                body: payload,
            });
            if (!res.ok) {
                throw new Error('Upload failed. Choose an image up to 5 MB.');
            }
            const json = (await res.json()) as { url: string };
            form.setData('cover_image_url', json.url);
        } catch (err) {
            setUploadError(err instanceof Error ? err.message : 'Upload failed.');
        } finally {
            setUploading(false);
        }
    };

    const dispatchNow = () => {
        if (!article) {
            return;
        }
        router.post(`/cp/articles/${article.id}/dispatch`, {}, { preserveScroll: true });
    };

    async function generateBrief() {
        if (
            !article ||
            !briefProvider ||
            !(await dialogs.confirm({
                title: 'Generate editorial brief?',
                description: 'The saved headline will be sent to the provider. Token charges may apply.',
                confirmLabel: 'Generate brief',
            }))
        )
            return;
        setBriefLoading(true);
        setBriefError('');
        setBrief('');
        try {
            const response = await fetch('/cp/articles/' + article.id + '/editorial-brief', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                    Accept: 'application/json',
                    'X-XSRF-TOKEN': getXsrfToken(),
                },
                body: JSON.stringify({ provider_id: Number(briefProvider) }),
            });
            if (!response.ok) throw new Error('Could not generate the brief.');
            const result = (await response.json()) as { brief?: string; error?: string };
            if (result.error) throw new Error(result.error);
            setBrief(result.brief ?? '');
        } catch (error) {
            setBriefError(error instanceof Error ? error.message : 'Could not generate the brief.');
        } finally {
            setBriefLoading(false);
        }
    }

    const [beforeRewrite, setBeforeRewrite] = useState<typeof form.data | null>(null);
    const latestData = useRef(form.data);
    useEffect(() => {
        latestData.current = form.data;
    }, [form.data]);
    async function generateDraft() {
        if (!briefProvider || draftLoading || form.processing || article?.draft_generation_status === 'queued') return;
        const snapshot = form.data;
        const doc = new DOMParser().parseFromString(snapshot.body, 'text/html');
        const text =
            Array.from(doc.querySelectorAll('p,h2,h3'))
                .map((p) => p.textContent)
                .join('\n\n') || doc.body.textContent;
        const notes = [text, draftNotes].filter(Boolean).join('\n\n').trim();
        if (!notes) {
            setDraftError('Add article text or verified notes before rewriting.');
            return;
        }
        if (Array.from(notes).length > 100000) {
            setDraftError('Text exceeds 100,000 characters. Shorten it before sending.');
            return;
        }
        setDraftLoading(true);
        setDraftError('');
        try {
            const response = await fetch(article ? '/cp/articles/' + article.id + '/draft' : '/cp/article-draft', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                    Accept: 'application/json',
                    'X-XSRF-TOKEN': getXsrfToken(),
                },
                body: JSON.stringify({ provider_id: Number(briefProvider), notes, title: snapshot.title }),
            });
            if (!response.ok) throw new Error('Could not generate the article.');
            const result = (await response.json()) as {
                draft?: Pick<
                    typeof form.data,
                    'title' | 'summary' | 'body' | 'meta_title' | 'meta_description' | 'tags' | 'social_caption'
                >;
                error?: string;
            };
            if (!result.draft) throw new Error(result.error ?? 'The provider returned no draft.');
            if (JSON.stringify(latestData.current) !== JSON.stringify(snapshot))
                throw new Error('Draft changed during rewriting. Your edits were kept.');
            setBeforeRewrite(snapshot);
            const draft = result.draft;
            if (!draft.tags) draft.tags = snapshot.tags;
            form.setData((data) => ({ ...data, ...draft, is_ai_assisted: true }));
        } catch (error) {
            setDraftError(error instanceof Error ? error.message : 'Could not generate the article.');
        } finally {
            setDraftLoading(false);
        }
    }

    const seoPreviewTitle = form.data.meta_title.trim() || form.data.title.trim() || 'Article headline';
    const seoPreviewDesc =
        form.data.meta_description.trim() ||
        form.data.summary.trim() ||
        'Your description will appear here in search and social previews.';

    return (
        <CpLayout
            title={isEditing ? 'Edit article' : 'New article'}
            actions={
                <div className="flex flex-wrap items-center gap-2">
                    {isEditing && article && (
                        <a
                            href={articleUrl(article)}
                            target="_blank"
                            rel="noreferrer"
                            className="rounded-xl border border-neutral-200 bg-white px-3.5 py-2 text-xs font-semibold text-neutral-700 hover:border-[#E10600] dark:border-neutral-700 dark:bg-neutral-900 dark:text-neutral-200"
                        >
                            <Eye size={15} className="mr-1 inline" /> Preview saved
                        </a>
                    )}
                    {form.data.status === 'draft' && (
                        <button
                            type="button"
                            disabled={draftLoading || form.processing || Boolean(recoverable)}
                            onClick={() => submitWithStatus('pending_review')}
                            className="cp-btn"
                        >
                            Submit for review
                        </button>
                    )}
                    <button
                        type="button"
                        className="cp-primary"
                        disabled={draftLoading || form.processing || Boolean(recoverable) || uploading}
                        onClick={() => submitWithStatus(form.data.status)}
                    >
                        {form.processing ? 'Saving…' : actionLabel}
                    </button>
                </div>
            }
        >
            {article && providers.length > 0 && (
                <details className="panel mb-4 space-y-3">
                    <summary className="cursor-pointer font-bold mb-3">Reporting brief</summary>
                    <p className="text-sm text-neutral-500">
                        Generate reporting questions from the saved headline. Review the result before using it.
                    </p>
                    <div className="flex flex-wrap gap-3">
                        <select
                            aria-label="LLM provider"
                            value={briefProvider}
                            onChange={(e) => setBriefProvider(e.target.value)}
                            className="rounded-lg border border-neutral-300 bg-transparent p-2 dark:border-neutral-700"
                        >
                            {providers.map((provider) => (
                                <option key={provider.id} value={provider.id}>
                                    {provider.name}
                                </option>
                            ))}
                        </select>
                        <button
                            type="button"
                            className="cp-btn"
                            disabled={!briefProvider || briefLoading}
                            onClick={generateBrief}
                        >
                            {briefLoading ? 'Generating…' : 'Generate brief'}
                        </button>
                    </div>
                    {briefError && (
                        <p role="alert" className="text-red-600">
                            {briefError}
                        </p>
                    )}
                    {brief && <pre className="whitespace-pre-wrap text-sm">{brief}</pre>}
                </details>
            )}
            {article &&
                editor &&
                providers.length === 0 &&
                (article.status === 'draft' || article.status === 'pending_review') && (
                    <p className="panel mb-4 text-sm">Configure an enabled LLM provider to generate article drafts.</p>
                )}
            {recoverable && (
                <div className="panel mb-4 flex flex-wrap items-center gap-3">
                    This tab has an unsaved draft.
                    <button className="cp-btn" onClick={recover}>
                        Restore draft
                    </button>
                    <button className="cp-btn" onClick={() => setRecoverable(false)}>
                        Discard
                    </button>
                </div>
            )}
            {backup && <p className="mb-3 text-sm text-neutral-500">{backup}</p>}
            {form.hasErrors && (
                <div role="alert" className="mb-4 text-red-600">
                    {Object.values(form.errors).join(' ')}
                </div>
            )}
            {article?.source_url && (
                <div className="panel mb-4 text-sm">
                    Source ·{' '}
                    <a className="text-blue-700 underline" href={article.source_url} target="_blank" rel="noreferrer">
                        Verify original source
                    </a>
                    {article.draft_generation_status === 'queued' && (
                        <p className="mt-2 text-blue-700">Article writing is queued.</p>
                    )}
                    {article.draft_generation_error && (
                        <p role="alert" className="mt-2 text-red-600">
                            {article.draft_generation_error}
                        </p>
                    )}
                    <p className="mt-1 text-neutral-500">
                        Verify facts and replace the lead with an original report before publishing.
                    </p>
                </div>
            )}
            <form onSubmit={handleSubmit} className="grid gap-6 lg:grid-cols-12">
                {/* Main Editorial Canvas */}
                <div className="space-y-5 lg:col-span-8">
                    <div className="rounded-2xl border border-neutral-200 bg-white p-6 dark:border-neutral-800 dark:bg-[#14161D]">
                        <div className="space-y-4">
                            <div>
                                <label className="mb-1.5 block text-xs font-bold text-neutral-700 dark:text-neutral-300">
                                    Headline (Bangla) *
                                </label>
                                <input
                                    type="text"
                                    value={form.data.title}
                                    onChange={(e) => form.setData('title', e.target.value)}
                                    placeholder="Enter a headline in Bangla"
                                    className="w-full rounded-xl border border-neutral-300 bg-white px-4 py-3 font-display text-xl font-bold focus:border-[#E10600] focus:outline-none dark:border-neutral-700 dark:bg-neutral-900"
                                />
                                {form.errors.title && (
                                    <p className="mt-1 text-xs text-[#E10600]">{form.errors.title}</p>
                                )}
                            </div>

                            <div className="grid gap-4 sm:grid-cols-2">
                                <div>
                                    <label className="mb-1.5 block text-xs font-semibold text-neutral-600 dark:text-neutral-400">
                                        Subheading or kicker (optional)
                                    </label>
                                    <input
                                        type="text"
                                        value={form.data.subtitle}
                                        onChange={(e) => form.setData('subtitle', e.target.value)}
                                        placeholder="Enter a short subheading"
                                        className="w-full rounded-xl border border-neutral-300 bg-white px-3.5 py-2 text-sm focus:border-[#E10600] focus:outline-none dark:border-neutral-700 dark:bg-neutral-900"
                                    />
                                </div>
                                <div>
                                    <label className="mb-1.5 block text-xs font-semibold text-neutral-600 dark:text-neutral-400">
                                        URL slug (generated if blank)
                                    </label>
                                    <input
                                        type="text"
                                        value={form.data.slug}
                                        onChange={(e) => form.setData('slug', e.target.value)}
                                        placeholder="auto-generated-slug"
                                        className="w-full rounded-xl border border-neutral-300 bg-white px-3.5 py-2 text-sm focus:border-[#E10600] focus:outline-none dark:border-neutral-700 dark:bg-neutral-900"
                                    />
                                </div>
                            </div>

                            <div>
                                <label className="mb-1.5 block text-xs font-bold text-neutral-700 dark:text-neutral-300">
                                    Summary *
                                </label>
                                <textarea
                                    rows={2}
                                    value={form.data.summary}
                                    onChange={(e) => form.setData('summary', e.target.value)}
                                    placeholder="Summarize the story in one or two sentences"
                                    className="w-full rounded-xl border border-neutral-300 bg-white px-4 py-2.5 text-sm leading-relaxed focus:border-[#E10600] focus:outline-none dark:border-neutral-700 dark:bg-neutral-900"
                                />
                                {form.errors.summary && (
                                    <p className="mt-1 text-xs text-[#E10600]">{form.errors.summary}</p>
                                )}
                            </div>

                            {initialBullets.length > 0 && (
                                <>
                                    <div className="rounded-xl border border-neutral-200 bg-neutral-50/70 p-4 dark:border-neutral-800 dark:bg-neutral-900/50">
                                        <label className="mb-2 block text-xs font-bold text-[#E10600]">
                                            Key points
                                        </label>
                                        <div className="space-y-2">
                                            {bullets.map((val, idx) => (
                                                <input
                                                    key={idx}
                                                    type="text"
                                                    value={val}
                                                    onChange={(e) => {
                                                        const copy = [...bullets];
                                                        copy[idx] = e.target.value;
                                                        setBullets(copy);
                                                    }}
                                                    placeholder={`Key point ${idx + 1}`}
                                                    className="w-full rounded-lg border border-neutral-300 bg-white px-3 py-1.5 text-sm focus:border-[#E10600] focus:outline-none dark:border-neutral-700 dark:bg-neutral-950"
                                                />
                                            ))}
                                        </div>
                                    </div>
                                </>
                            )}
                            {editor &&
                                providers.length > 0 &&
                                (!article || ['draft', 'pending_review'].includes(article.status)) && (
                                    <div className="space-y-2">
                                        <div className="flex flex-wrap gap-2">
                                            <select
                                                className="cp-input min-w-0 flex-1"
                                                aria-label="Rewrite provider"
                                                value={briefProvider}
                                                disabled={draftLoading}
                                                onChange={(e) => setBriefProvider(e.target.value)}
                                            >
                                                {providers.map((p) => (
                                                    <option key={p.id} value={p.id}>
                                                        {p.name} · {p.max_tokens} tokens
                                                    </option>
                                                ))}
                                            </select>
                                            <button
                                                type="button"
                                                className="cp-primary"
                                                disabled={
                                                    !briefProvider ||
                                                    draftLoading ||
                                                    form.processing ||
                                                    article?.draft_generation_status === 'queued'
                                                }
                                                onClick={generateDraft}
                                            >
                                                {draftLoading ? 'Rewriting…' : 'Rewrite & fill SEO'}
                                            </button>
                                        </div>
                                        <details>
                                            <summary className="cursor-pointer text-xs font-medium">
                                                Additional reporting notes
                                            </summary>
                                            <textarea
                                                className="cp-input mt-2 w-full"
                                                value={draftNotes}
                                                onChange={(e) => setDraftNotes(e.target.value)}
                                            />
                                        </details>
                                        <p className="text-xs text-neutral-500">
                                            Uses the current body and notes. Replaces text and formatting, headline,
                                            summary, tags, SEO and social caption. Review before saving.{' '}
                                            {user?.role === 'admin' && (
                                                <a
                                                    className="underline"
                                                    href="/cp/llm-providers"
                                                    target="_blank"
                                                    rel="noreferrer"
                                                >
                                                    Token settings
                                                </a>
                                            )}
                                        </p>
                                        {draftError && (
                                            <p role="alert" className="text-sm text-red-600">
                                                {draftError}
                                            </p>
                                        )}
                                        {beforeRewrite && (
                                            <p role="status" className="text-sm">
                                                Rewrite applied ·{' '}
                                                <button
                                                    type="button"
                                                    className="underline"
                                                    onClick={() => {
                                                        const {
                                                            title,
                                                            summary,
                                                            body,
                                                            tags,
                                                            meta_title,
                                                            meta_description,
                                                            social_caption,
                                                            is_ai_assisted,
                                                        } = beforeRewrite;
                                                        form.setData((data) => ({
                                                            ...data,
                                                            title,
                                                            summary,
                                                            body,
                                                            tags,
                                                            meta_title,
                                                            meta_description,
                                                            social_caption,
                                                            is_ai_assisted,
                                                        }));
                                                        setBeforeRewrite(null);
                                                    }}
                                                >
                                                    Restore pre-rewrite draft
                                                </button>
                                            </p>
                                        )}
                                    </div>
                                )}
                            <div>
                                <label className="mb-1.5 block text-xs font-bold text-neutral-700 dark:text-neutral-300">
                                    Article body (rich text editor) *
                                </label>
                                <RichTextEditor
                                    assistant={
                                        editor
                                            ? (instance) => (
                                                  <ArticleAssistant
                                                      editor={instance}
                                                      providers={providers}
                                                      provider={briefProvider}
                                                      setProvider={setBriefProvider}
                                                      rewriting={draftLoading}
                                                      onRewrite={
                                                          !article ||
                                                          ['draft', 'pending_review'].includes(article.status)
                                                              ? generateDraft
                                                              : undefined
                                                      }
                                                      article={form.data}
                                                      admin={user?.role === 'admin'}
                                                      onApply={(field, value, assisted) =>
                                                          form.setData((data) => ({
                                                              ...data,
                                                              [field]: value,
                                                              is_ai_assisted: assisted,
                                                          }))
                                                      }
                                                  />
                                              )
                                            : undefined
                                    }
                                    key={String(restored)}
                                    value={form.data.body}
                                    onChange={(html) => form.setData('body', html)}
                                />
                                {form.errors.body && <p className="mt-1 text-xs text-[#E10600]">{form.errors.body}</p>}
                            </div>
                        </div>
                    </div>

                    {/* Cover Image & Media Library Picker */}
                    <div className="rounded-2xl border border-neutral-200 bg-white p-6 dark:border-neutral-800 dark:bg-[#14161D]">
                        <div className="mb-4 flex items-center justify-between">
                            <h2 className="font-display text-base font-bold">Cover image and caption</h2>
                            {mediaAssets.length > 0 && (
                                <button
                                    type="button"
                                    onClick={() => setMediaPickerOpen((prev) => !prev)}
                                    className="rounded-lg border border-neutral-300 px-3 py-1 text-xs font-semibold hover:border-[#E10600] hover:text-[#E10600] dark:border-neutral-700"
                                >
                                    {mediaPickerOpen ? 'Close library' : 'Choose from library'}
                                </button>
                            )}
                        </div>

                        {cover && (localCover || /^https?:\/\//i.test(cover)) && (
                            <div className="mb-4 flex flex-wrap items-center gap-4">
                                <img
                                    src={cover}
                                    alt="Cover preview"
                                    referrerPolicy="no-referrer"
                                    className="w-44 aspect-video rounded-lg object-cover bg-neutral-100"
                                />
                                <div className="flex-1 space-y-2 text-sm">
                                    {localCover ? (
                                        <a download className="cp-btn" href={cover}>
                                            Download image
                                        </a>
                                    ) : (
                                        article?.source_url &&
                                        cover === article.cover_image_url && (
                                            <>
                                                <button
                                                    type="button"
                                                    className="cp-btn"
                                                    disabled={uploading || draftLoading || form.processing}
                                                    onClick={copySourceImage}
                                                >
                                                    Save to Media & use as cover
                                                </button>
                                                <p className="text-xs text-neutral-500">
                                                    Check reuse rights and add the photo credit. Save the article to
                                                    keep the local cover.
                                                </p>
                                            </>
                                        )
                                    )}
                                </div>
                            </div>
                        )}
                        {mediaPickerOpen && mediaAssets.length > 0 && (
                            <div className="mb-4 grid grid-cols-3 gap-2.5 rounded-xl border border-neutral-200 bg-neutral-50 p-3 sm:grid-cols-6 dark:border-neutral-800 dark:bg-neutral-900">
                                {mediaAssets.map((asset) => (
                                    <button
                                        key={asset.id}
                                        type="button"
                                        onClick={() => {
                                            form.setData((data) => ({
                                                ...data,
                                                cover_image_url: asset.url,
                                                cover_caption: asset.caption ?? '',
                                            }));
                                            setMediaPickerOpen(false);
                                        }}
                                        className="overflow-hidden rounded-lg border border-neutral-200 hover:ring-2 hover:ring-[#E10600] dark:border-neutral-700"
                                    >
                                        <img
                                            src={asset.url}
                                            alt={asset.filename}
                                            className="h-16 w-full object-cover"
                                        />
                                    </button>
                                ))}
                            </div>
                        )}

                        <div className="grid gap-4 sm:grid-cols-2">
                            <div>
                                <label className="mb-1.5 block text-xs font-semibold text-neutral-600 dark:text-neutral-400">
                                    Image URL
                                </label>
                                <input
                                    type="text"
                                    inputMode="url"
                                    pattern="(https?://.+|/storage/.+)"
                                    title="Use a web address or a local Media URL"
                                    value={form.data.cover_image_url}
                                    onChange={(e) => form.setData('cover_image_url', e.target.value)}
                                    placeholder="https://..."
                                    className="w-full rounded-xl border border-neutral-300 bg-white px-3.5 py-2 text-sm focus:border-[#E10600] focus:outline-none dark:border-neutral-700 dark:bg-neutral-900"
                                />
                            </div>
                            <div>
                                <label className="mb-1.5 block text-xs font-semibold text-neutral-600 dark:text-neutral-400">
                                    Upload an image to the media library
                                </label>
                                <input
                                    type="file"
                                    accept="image/*"
                                    disabled={uploading}
                                    onChange={handleFileUpload}
                                    className="block w-full text-xs text-neutral-600 file:mr-3 file:rounded-lg file:border-0 file:bg-[#0D0E12] file:px-3 file:py-2 file:text-xs file:font-semibold file:text-white hover:file:bg-[#E10600]"
                                />
                                {uploading && <p className="mt-1 text-xs text-neutral-500">Uploading…</p>}
                                {uploadError && <p className="mt-1 text-xs text-[#E10600]">{uploadError}</p>}
                            </div>
                        </div>
                        <div className="mt-4">
                            <label className="mb-1.5 block text-xs font-semibold text-neutral-600 dark:text-neutral-400">
                                Image caption
                            </label>
                            <input
                                type="text"
                                value={form.data.cover_caption}
                                onChange={(e) => form.setData('cover_caption', e.target.value)}
                                placeholder="Enter a caption or photo credit"
                                className="w-full rounded-xl border border-neutral-300 bg-white px-3.5 py-2 text-sm focus:border-[#E10600] focus:outline-none dark:border-neutral-700 dark:bg-neutral-900"
                            />
                        </div>
                    </div>

                    {/* SEO & Tags */}
                    <details className="panel">
                        <summary className="cursor-pointer font-bold">Keywords and SEO</summary>
                        <div className="mt-4 space-y-4">
                            <ArticleKeywords article={form.data} onChange={(value) => form.setData('tags', value)} />
                            <div className="grid gap-4 sm:grid-cols-2">
                                <div>
                                    <label className="mb-1 block text-xs font-semibold text-neutral-600 dark:text-neutral-400">
                                        Meta title (optional)
                                    </label>
                                    <input
                                        type="text"
                                        aria-label="Meta title"
                                        maxLength={255}
                                        value={form.data.meta_title}
                                        onChange={(e) => form.setData('meta_title', e.target.value)}
                                        placeholder="Defaults to the headline"
                                        className="w-full rounded-xl border border-neutral-300 bg-white px-3.5 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                    />
                                </div>
                                <div>
                                    <label className="mb-1 block text-xs font-semibold text-neutral-600 dark:text-neutral-400">
                                        Meta description (optional)
                                    </label>
                                    <input
                                        type="text"
                                        aria-label="Meta description"
                                        value={form.data.meta_description}
                                        onChange={(e) => form.setData('meta_description', e.target.value)}
                                        placeholder="Defaults to the summary"
                                        className="w-full rounded-xl border border-neutral-300 bg-white px-3.5 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                    />
                                </div>
                            </div>

                            {/* Google Snippet Preview */}
                            <div className="rounded-xl border border-neutral-200 bg-neutral-50 p-4 dark:border-neutral-800 dark:bg-neutral-950">
                                <p className="text-[11px] font-semibold text-neutral-400">
                                    Search preview (approximate)
                                </p>
                                <p className="mt-1 text-xs text-emerald-700 dark:text-emerald-400">
                                    news › {article?.id ?? '…'} › {form.data.slug || 'article-slug'}
                                </p>
                                <p className="mt-0.5 text-base font-semibold text-blue-700 dark:text-blue-400">
                                    {seoPreviewTitle} | কালোচোখ
                                </p>
                                <p className="mt-0.5 line-clamp-2 text-xs text-neutral-600 dark:text-neutral-400">
                                    {seoPreviewDesc}
                                </p>
                            </div>
                        </div>
                    </details>
                </div>

                {/* Right Editorial Inspector */}
                <div className="space-y-5 lg:col-span-4">
                    <div className="rounded-2xl border border-neutral-200 bg-white p-5 dark:border-neutral-800 dark:bg-[#14161D]">
                        <h2 className="mb-4 font-display text-base font-bold">Publishing</h2>
                        <div className="space-y-4">
                            <div>
                                <label className="mb-1 block text-xs font-semibold text-neutral-600 dark:text-neutral-400">
                                    Article status
                                </label>
                                <select
                                    value={form.data.status}
                                    onChange={(e) => form.setData('status', e.target.value as ArticleStatus)}
                                    className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                >
                                    <option value="draft">Draft</option>
                                    <option value="pending_review">In review</option>
                                    {editor && (
                                        <>
                                            <option value="scheduled">Scheduled</option>
                                            <option value="published">Published</option>
                                            <option value="archived">Archived</option>
                                        </>
                                    )}
                                </select>
                            </div>

                            {form.data.status === 'scheduled' && (
                                <div>
                                    <label className="mb-1 block text-xs font-semibold text-[#E10600]">
                                        Publish at (Dhaka time)
                                    </label>
                                    <input
                                        type="datetime-local"
                                        required
                                        value={form.data.scheduled_at}
                                        onChange={(e) => form.setData('scheduled_at', e.target.value)}
                                        className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                    />
                                </div>
                            )}

                            <div>
                                <label className="mb-1 block text-xs font-semibold text-neutral-600 dark:text-neutral-400">
                                    Category
                                </label>
                                <select
                                    value={form.data.category_id}
                                    onChange={(e) => form.setData('category_id', Number(e.target.value))}
                                    className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                >
                                    {categories.map((cat) => (
                                        <option key={cat.id} value={cat.id}>
                                            {cat.name_bn}
                                        </option>
                                    ))}
                                </select>
                            </div>

                            <div>
                                <label className="mb-1 block text-xs font-semibold text-neutral-600 dark:text-neutral-400">
                                    Assigned author
                                </label>
                                <select
                                    disabled={!editor}
                                    value={form.data.author_id ?? ''}
                                    onChange={(e) =>
                                        form.setData('author_id', e.target.value ? Number(e.target.value) : null)
                                    }
                                    className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                >
                                    {authors.map((a) => (
                                        <option key={a.id} value={a.id}>
                                            {a.name} ({a.role})
                                        </option>
                                    ))}
                                </select>
                            </div>

                            <div>
                                <label className="mb-1 block text-xs font-semibold text-neutral-600 dark:text-neutral-400">
                                    Byline or source
                                </label>
                                <input
                                    type="text"
                                    value={form.data.source_name}
                                    onChange={(e) => form.setData('source_name', e.target.value)}
                                    className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-sm dark:border-neutral-700 dark:bg-neutral-900"
                                />
                            </div>

                            {editor && (
                                <div className="space-y-2 border-t border-neutral-100 pt-3 text-sm dark:border-neutral-800">
                                    <label className="flex items-center gap-2.5">
                                        <input
                                            type="checkbox"
                                            checked={form.data.is_breaking}
                                            onChange={(e) => form.setData('is_breaking', e.target.checked)}
                                            className="rounded border-neutral-300 text-[#E10600] focus:ring-[#E10600]"
                                        />
                                        <span className="font-semibold text-[#E10600]">Show in breaking news</span>
                                    </label>
                                    <label className="flex items-center gap-2.5">
                                        <input
                                            type="checkbox"
                                            checked={form.data.is_featured}
                                            onChange={(e) => form.setData('is_featured', e.target.checked)}
                                            className="rounded border-neutral-300 text-[#E10600] focus:ring-[#E10600]"
                                        />
                                        <span className="font-medium">Feature on homepage</span>
                                    </label>
                                </div>
                            )}
                        </div>
                    </div>

                    {editor && (
                        <>
                            <div className="rounded-2xl border border-neutral-200 bg-white p-5 dark:border-neutral-800 dark:bg-[#14161D]">
                                <h2 className="mb-1 font-display text-base font-bold">Publishing channels</h2>
                                <p className="mb-3 text-xs text-neutral-500">
                                    {form.data.publish_web
                                        ? 'This article will appear on the website when published.'
                                        : 'Website is off. Readers will not see this article on the site.'}
                                </p>
                                <div className="space-y-2 text-sm">
                                    {[
                                        { key: 'publish_web' as const, label: 'Website' },
                                        { key: 'publish_telegram' as const, label: 'Telegram channel' },
                                        { key: 'publish_facebook' as const, label: 'Facebook page' },
                                        { key: 'publish_instagram' as const, label: 'Instagram' },
                                        { key: 'publish_x' as const, label: 'X' },
                                    ].map((item) => (
                                        <label key={item.key} className="flex items-center gap-2.5">
                                            <input
                                                type="checkbox"
                                                checked={form.data[item.key]}
                                                onChange={(e) => form.setData(item.key, e.target.checked)}
                                                className="rounded border-neutral-300 text-[#E10600] focus:ring-[#E10600]"
                                            />
                                            <span>{item.label}</span>
                                        </label>
                                    ))}
                                </div>

                                <div className="mt-4">
                                    <label className="mb-1 block text-xs font-semibold text-neutral-600 dark:text-neutral-400">
                                        Social caption (optional)
                                    </label>
                                    <textarea
                                        rows={2}
                                        value={form.data.social_caption}
                                        onChange={(e) => form.setData('social_caption', e.target.value)}
                                        placeholder="Defaults to the summary"
                                        className="w-full rounded-xl border border-neutral-300 bg-white px-3 py-2 text-xs focus:border-[#E10600] focus:outline-none dark:border-neutral-700 dark:bg-neutral-900"
                                    />
                                </div>

                                {isEditing && article && article.status === 'published' && (
                                    <button
                                        type="button"
                                        disabled={form.isDirty}
                                        title="Save your changes before sharing"
                                        onClick={dispatchNow}
                                        className="mt-3 w-full rounded-xl bg-[#0D0E12] px-3 py-2 text-xs font-bold text-white hover:bg-[#E10600]"
                                    >
                                        Share on selected channels now
                                    </button>
                                )}
                            </div>
                        </>
                    )}
                    {/* Live Photocard Preview */}
                    <details className="panel ">
                        <summary className="cursor-pointer font-bold mb-3">Social card preview</summary>
                        <PhotocardPreview
                            title={form.data.title}
                            categoryName={selectedCategory?.name_bn ?? 'Latest'}
                            coverImageUrl={form.data.cover_image_url || null}
                            isBreaking={form.data.is_breaking}
                        />
                    </details>

                    {isEditing && dispatches.length > 0 && (
                        <details className="panel ">
                            <summary className="cursor-pointer font-bold mb-3">Delivery history</summary>
                            <div className="space-y-2 text-xs">
                                {dispatches.map((d) => (
                                    <div
                                        key={d.id}
                                        className="rounded-lg border border-neutral-100 p-2.5 dark:border-neutral-800"
                                    >
                                        <div className="flex items-center justify-between font-bold uppercase">
                                            <span>{d.platform}</span>
                                            <span>{d.status}</span>
                                        </div>
                                        {d.error_message && (
                                            <p className="mt-1 text-amber-700 dark:text-amber-400">{d.error_message}</p>
                                        )}
                                    </div>
                                ))}
                            </div>
                        </details>
                    )}

                    <div className="flex gap-2">
                        <Link
                            href="/cp/articles"
                            className="flex-1 rounded-xl border border-neutral-300 bg-white py-2.5 text-center text-xs font-bold text-neutral-700 dark:border-neutral-700 dark:bg-neutral-900 dark:text-neutral-200"
                        >
                            Back
                        </Link>
                        <button
                            type="submit"
                            disabled={draftLoading || form.processing || Boolean(recoverable) || uploading}
                            className="flex-1 rounded-xl bg-[#E10600] py-2.5 text-xs font-bold text-white hover:opacity-90"
                        >
                            {actionLabel}
                        </button>
                    </div>
                </div>
            </form>
        </CpLayout>
    );
}
