import { Download, ImagePlus, RotateCcw, Save } from 'lucide-react';
import { useEffect, useRef, useState, type ChangeEvent } from 'react';
import { useDialogs } from '../../components/Dialogs';
import { CpLayout, useStaff } from '../../layouts/CpLayout';
import { cardDrafts, type PhotoCardDraft } from '../../lib/photoCardDrafts';
import {
    cardFormats,
    cardTemplates,
    defaultCard,
    drawCard,
    type CardDesign,
    type CardFormat,
    type CardTemplate,
} from '../../lib/photoCards';
import type { MediaAsset } from '../../types/news';

function useCardImage(source: string | null) {
    const [image, setImage] = useState<HTMLImageElement | null>(null);
    const [failed, setFailed] = useState(false);
    useEffect(() => {
        setImage(null);
        setFailed(false);
        if (!source) return;
        const next = new Image();
        next.crossOrigin = 'anonymous';
        next.onload = () => setImage(next);
        next.onerror = () => setFailed(true);
        next.src = source;
        return () => {
            next.onload = null;
            next.onerror = null;
        };
    }, [source]);
    return { image, failed };
}

function pngBlob(canvas: HTMLCanvasElement): Promise<Blob> {
    return new Promise((resolve, reject) => {
        try {
            canvas.toBlob((blob) => (blob ? resolve(blob) : reject(new Error('PNG export failed.'))), 'image/png');
        } catch {
            reject(new Error('This image cannot be exported. Upload a local copy or use a CORS-enabled image.'));
        }
    });
}

function TemplatePreview({ template }: { template: CardTemplate }) {
    return (
        <span aria-hidden="true" className="relative block h-11 w-20 shrink-0 overflow-hidden rounded bg-slate-700">
            {template === 'brand' && <span className="absolute inset-0 bg-[#f6f6f5]" />}
            {template === 'brand' && <span className="absolute inset-x-0 top-2 h-5 bg-slate-500" />}
            {template === 'brand' && <span className="absolute inset-x-0 bottom-0 h-1.5 bg-slate-900" />}
            {template === 'split' && <span className="absolute inset-y-0 left-0 w-[47%] bg-[#f6f3ed]" />}
            {template === 'frame' && <span className="absolute inset-x-0 bottom-0 h-[43%] bg-[#f6f3ed]" />}
            <span
                className={
                    'absolute h-1.5 w-5 bg-red-600 ' +
                    (template === 'brand'
                        ? 'bottom-3 left-1'
                        : template === 'frame'
                          ? 'bottom-4 left-1'
                          : 'left-1 top-3')
                }
            />
            <span
                className={
                    'absolute left-1 h-1 w-7 ' +
                    (template === 'brand'
                        ? 'bottom-2 bg-slate-800'
                        : template === 'headline'
                          ? 'bottom-2 bg-white'
                          : template === 'split'
                            ? 'top-6 bg-slate-800'
                            : 'bottom-1 bg-slate-800')
                }
            />
        </span>
    );
}

export default function PhotoCards({ assets, selected }: { assets: MediaAsset[]; selected: MediaAsset | null }) {
    const dialogs = useDialogs();
    const { user } = useStaff();
    const canvas = useRef<HTMLCanvasElement>(null);
    const [design, setDesign] = useState<CardDesign>({ ...defaultCard });
    const [panel, setPanel] = useState('Photo');
    const [source, setSource] = useState<string | null>(selected?.url ?? null);
    const [library, setLibrary] = useState(assets);
    const [search, setSearch] = useState('');
    const [notice, setNotice] = useState('');
    const [saving, setSaving] = useState(false);
    const [fontReady, setFontReady] = useState(false);
    const [drafts, setDrafts] = useState<PhotoCardDraft[]>([]);
    const [draftId, setDraftId] = useState<string | null>(null);
    const photo = useCardImage(source);
    const logo = useCardImage(
        design.logo === 'full' ? '/images/kalochokh-logo-full.png' : '/images/kalochokh-mark.png',
    );

    useEffect(() => {
        if (!user) return;
        void cardDrafts(user.id, { type: 'list' })
            .then(setDrafts)
            .catch(() => setNotice('Local draft storage is unavailable.'));
    }, [user]);
    useEffect(() => {
        let active = true;
        void document.fonts.ready.then(() => {
            if (active) setFontReady(true);
        });
        return () => {
            active = false;
        };
    }, []);
    useEffect(() => {
        return () => {
            if (source?.startsWith('blob:')) URL.revokeObjectURL(source);
        };
    }, [source]);
    useEffect(() => {
        if (canvas.current) drawCard(canvas.current, design, photo.image, logo.image);
    }, [design, photo.image, logo.image, fontReady]);

    function update<K extends keyof CardDesign>(key: K, value: CardDesign[K]) {
        setDesign((previous) => ({ ...previous, [key]: value }));
        setNotice('');
    }

    function upload(event: ChangeEvent<HTMLInputElement>) {
        const file = event.target.files?.[0];
        if (!file) return;
        if (!file.type.startsWith('image/') || file.size > 15 * 1024 * 1024) {
            setNotice('Choose an image under 15 MB.');
        } else {
            setSource(URL.createObjectURL(file));
            setDesign((previous) => ({ ...previous, zoom: 1, focusX: 50, focusY: 50 }));
            setNotice('');
        }
        event.target.value = '';
    }

    function chooseAsset(asset: MediaAsset) {
        setSource(asset.url);
        setDesign((previous) => ({ ...previous, zoom: 1, focusX: 50, focusY: 50 }));
        setNotice('');
    }

    async function exportCard(save: boolean) {
        if (!canvas.current || !photo.image || !logo.image) return;
        setNotice('');
        setSaving(true);
        try {
            await document.fonts.ready;
            drawCard(canvas.current, design, photo.image, logo.image);
            const blob = await pngBlob(canvas.current);
            const filename = 'kalochokh-card-' + Date.now() + '.png';
            if (!save) {
                const url = URL.createObjectURL(blob);
                const link = document.createElement('a');
                link.href = url;
                link.download = filename;
                link.click();
                window.setTimeout(() => URL.revokeObjectURL(url), 1000);
                setNotice('PNG downloaded.');
                return;
            }
            const data = new FormData();
            data.append('image', blob, filename);
            data.append('caption', design.headline.slice(0, 255));
            const token = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/)?.[1];
            const response = await fetch('/cp/uploads', {
                method: 'POST',
                headers: { Accept: 'application/json', 'X-XSRF-TOKEN': token ? decodeURIComponent(token) : '' },
                body: data,
            });
            if (!response.ok) throw new Error('Could not save to the media library. PNG uploads must be under 5 MB.');
            const result = (await response.json()) as { id: number; url: string };
            setLibrary((previous) => [
                {
                    id: result.id,
                    uploaded_by: null,
                    url: result.url,
                    filename,
                    caption: design.headline,
                    mime_type: 'image/png',
                    size_bytes: blob.size,
                    created_at: new Date().toISOString(),
                },
                ...previous,
            ]);
            setNotice('Saved to the media library.');
        } catch (error) {
            setNotice(error instanceof Error ? error.message : 'Could not export this card.');
        } finally {
            setSaving(false);
        }
    }

    async function reset() {
        if (
            !(await dialogs.confirm({
                title: 'Reset photo card?',
                description: 'Your current edits and photo selection will be cleared.',
                confirmLabel: 'Reset card',
            }))
        )
            return;
        setDesign({ ...defaultCard });
        setSource(null);
        setDraftId(null);
        setNotice('');
    }

    async function saveDraft() {
        if (!user) return;
        try {
            const image = source?.startsWith('blob:') ? await (await fetch(source)).blob() : null;
            const id = draftId ?? crypto.randomUUID();
            const draft: PhotoCardDraft = {
                id,
                design: { ...design },
                image,
                imageUrl: image ? null : source,
                updatedAt: Date.now(),
            };
            setDrafts(await cardDrafts(user.id, { type: 'save', draft }));
            setDraftId(id);
            setNotice('Editable draft saved in this browser.');
        } catch {
            setNotice('Could not save the local draft. Check browser storage availability.');
        }
    }

    async function openDraft(draft: PhotoCardDraft) {
        if (
            !(await dialogs.confirm({
                title: 'Open draft?',
                description: 'This replaces the current editor contents.',
                confirmLabel: 'Open draft',
            }))
        )
            return;
        setDesign({ ...defaultCard, ...draft.design });
        setSource(draft.image ? URL.createObjectURL(draft.image) : draft.imageUrl);
        setDraftId(draft.id);
        setPanel('Photo');
        setNotice('Draft opened.');
    }

    async function deleteDraft(draft: PhotoCardDraft) {
        if (
            !user ||
            !(await dialogs.confirm({
                title: 'Delete local draft?',
                description: 'This removes the editable draft from this browser.',
                tone: 'danger',
                confirmLabel: 'Delete draft',
            }))
        )
            return;
        try {
            setDrafts(await cardDrafts(user.id, { type: 'delete', id: draft.id }));
            if (draftId === draft.id) setDraftId(null);
            setNotice('Draft deleted.');
        } catch {
            setNotice('Could not delete the local draft.');
        }
    }

    const ready = Boolean(photo.image && logo.image && !photo.failed && !logo.failed && design.headline.trim());
    const visibleAssets = library.filter((asset) =>
        (asset.filename + ' ' + (asset.caption ?? '')).toLowerCase().includes(search.toLowerCase()),
    );
    const field = 'cp-input mt-1 block w-full';
    return (
        <CpLayout
            title="Photo cards"
            actions={
                <div className="flex flex-wrap gap-2">
                    <button className="cp-btn" onClick={() => void saveDraft()}>
                        <Save size={16} /> Save draft
                    </button>
                    <button className="cp-primary" disabled={!ready || saving} onClick={() => void exportCard(false)}>
                        <Download size={16} /> Export PNG
                    </button>
                </div>
            }
        >
            <div className="grid items-start gap-5 lg:grid-cols-[minmax(0,1fr)_minmax(350px,40%)]">
                <section className="panel lg:sticky lg:top-5">
                    <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
                        <h2 className="text-lg font-bold">Live preview</h2>
                        <span className="text-sm text-neutral-500">{cardFormats[design.format].label}</span>
                    </div>
                    <canvas
                        ref={canvas}
                        aria-label="Photo card preview"
                        className="mx-auto block h-auto max-h-[35vh] w-auto max-w-full rounded bg-neutral-800 shadow-sm lg:max-h-[54vh]"
                    />
                    {(!source || photo.failed || logo.failed) && (
                        <p className="mt-3 text-sm text-neutral-500">
                            {photo.failed || logo.failed
                                ? 'Image could not be loaded. Try uploading a local photo.'
                                : 'Add a photo to enable export.'}
                        </p>
                    )}
                    {notice && (
                        <p role="status" className="mt-3 text-sm font-medium">
                            {notice}
                        </p>
                    )}
                    <div className="mt-4 flex flex-wrap justify-between gap-2">
                        <button className="cp-btn" onClick={reset}>
                            <RotateCcw size={16} /> Reset
                        </button>
                        <button className="cp-btn" disabled={!ready || saving} onClick={() => void exportCard(true)}>
                            <Save size={16} /> Save to media
                        </button>
                    </div>
                </section>
                <section className="panel">
                    <div
                        role="group"
                        aria-label="Card tools"
                        className="mb-5 flex flex-wrap gap-x-3 border-b border-neutral-200 dark:border-neutral-700"
                    >
                        {['Photo', 'Layout', 'Text', 'Style', 'Drafts'].map((name) => (
                            <button
                                type="button"
                                key={name}
                                aria-pressed={panel === name}
                                onClick={() => setPanel(name)}
                                className="border-b-2 border-transparent py-2 text-sm font-semibold text-neutral-500 hover:text-red-600 aria-pressed:border-red-600 aria-pressed:text-red-600 dark:aria-pressed:text-red-400"
                            >
                                {name}
                            </button>
                        ))}
                    </div>
                    {panel === 'Photo' && (
                        <div>
                            <label className="cp-btn cursor-pointer">
                                <ImagePlus size={17} /> Upload photo
                                <input type="file" accept="image/*" className="sr-only" onChange={upload} />
                            </label>
                            {source && (
                                <div className="mt-4 grid gap-3">
                                    {(
                                        [
                                            ['zoom', 'Zoom', 1, 3, 0.05],
                                            ['focusX', 'Horizontal position', 0, 100, 1],
                                            ['focusY', 'Vertical position', 0, 100, 1],
                                        ] as const
                                    ).map(([key, title, min, max, step]) => (
                                        <label key={key} className="text-sm font-semibold">
                                            {title}
                                            <input
                                                type="range"
                                                className="mt-2 block w-full accent-red-700"
                                                min={min}
                                                max={max}
                                                step={step}
                                                value={design[key]}
                                                onChange={(e) => update(key, Number(e.target.value))}
                                            />
                                        </label>
                                    ))}
                                </div>
                            )}
                            <details className="mt-5">
                                <summary className="cursor-pointer text-sm font-semibold">
                                    Choose from recent media
                                </summary>
                                <input
                                    className={field}
                                    type="search"
                                    aria-label="Search recent media"
                                    placeholder="Search recent images"
                                    value={search}
                                    onChange={(e) => setSearch(e.target.value)}
                                />
                                <div className="mt-3 grid max-h-72 grid-cols-3 gap-2 overflow-auto sm:grid-cols-4">
                                    {visibleAssets.map((asset) => (
                                        <button
                                            type="button"
                                            key={asset.id}
                                            className="overflow-hidden rounded border border-neutral-300 text-left"
                                            onClick={() => chooseAsset(asset)}
                                            title={asset.filename}
                                        >
                                            <img
                                                src={asset.url}
                                                alt={asset.filename}
                                                className="aspect-video w-full object-cover"
                                            />
                                            <span className="block truncate px-1 py-1 text-xs">{asset.filename}</span>
                                        </button>
                                    ))}
                                </div>
                                {!visibleAssets.length && (
                                    <p className="mt-2 text-sm text-neutral-500">No matching recent images.</p>
                                )}
                            </details>
                        </div>
                    )}
                    {panel === 'Layout' && (
                        <div className="grid gap-5">
                            <label className="text-sm font-semibold">
                                Format
                                <select
                                    className={field}
                                    value={design.format}
                                    onChange={(e) => update('format', e.target.value as CardFormat)}
                                >
                                    {Object.entries(cardFormats).map(([key, format]) => (
                                        <option key={key} value={key}>
                                            {format.label}
                                        </option>
                                    ))}
                                </select>
                            </label>
                            <div>
                                <h2 className="mb-3 text-lg font-bold">Template</h2>
                                <div className="grid grid-cols-2 gap-2">
                                    {cardTemplates.map((template) => (
                                        <button
                                            type="button"
                                            key={template.id}
                                            title={template.description}
                                            aria-pressed={design.template === template.id}
                                            onClick={() => update('template', template.id)}
                                            className={
                                                'flex flex-col items-center gap-2 rounded-lg border p-3 text-left ' +
                                                (design.template === template.id
                                                    ? 'border-red-600 bg-red-50 text-red-900 dark:bg-red-950 dark:text-red-100'
                                                    : 'border-neutral-300 dark:border-neutral-700')
                                            }
                                        >
                                            <TemplatePreview template={template.id} />
                                            <strong className="block text-sm">{template.name}</strong>
                                        </button>
                                    ))}
                                </div>
                            </div>
                        </div>
                    )}
                    {panel === 'Text' && (
                        <div className="grid gap-4">
                            <label className="text-sm font-semibold">
                                Headline
                                <textarea
                                    className={field}
                                    rows={3}
                                    maxLength={220}
                                    value={design.headline}
                                    onChange={(e) => update('headline', e.target.value)}
                                />
                            </label>
                            <label className="text-sm font-semibold">
                                Description
                                <textarea
                                    className={field}
                                    rows={2}
                                    maxLength={180}
                                    value={design.description}
                                    onChange={(e) => update('description', e.target.value)}
                                />
                            </label>
                            <label className="text-sm font-semibold">
                                Category label
                                <input
                                    className={field}
                                    maxLength={30}
                                    value={design.label}
                                    onChange={(e) => update('label', e.target.value)}
                                />
                            </label>
                            <label className="text-sm font-semibold">
                                Photo credit
                                <input
                                    className={field}
                                    maxLength={80}
                                    value={design.credit}
                                    onChange={(e) => update('credit', e.target.value)}
                                />
                            </label>
                        </div>
                    )}
                    {panel === 'Style' && (
                        <div className="grid gap-4">
                            <label className="text-sm font-semibold">
                                Brand logo
                                <select
                                    className={field}
                                    value={design.logo}
                                    onChange={(e) => update('logo', e.target.value as CardDesign['logo'])}
                                >
                                    <option value="full">Full logo</option>
                                    <option value="mark">Brand mark</option>
                                </select>
                            </label>
                            {design.template === 'brand' && (
                                <details className="rounded-lg border border-neutral-300 p-3 dark:border-neutral-700">
                                    <summary className="cursor-pointer text-sm font-semibold">Brand text</summary>
                                    <div className="mt-3 grid gap-3">
                                        {(
                                            [
                                                ['tagline', 'Header tagline', 80],
                                                ['website', 'Footer website', 80],
                                                ['brandName', 'Footer brand name', 40],
                                            ] as const
                                        ).map(([key, title, limit]) => (
                                            <label key={key} className="text-sm font-semibold">
                                                {title}
                                                <input
                                                    className={field}
                                                    maxLength={limit}
                                                    value={design[key]}
                                                    onChange={(e) => update(key, e.target.value)}
                                                />
                                            </label>
                                        ))}
                                    </div>
                                </details>
                            )}
                            {design.format === 'story' && (
                                <p className="text-sm text-neutral-500">
                                    The branded story template reserves space at the top and bottom for platform
                                    controls.
                                </p>
                            )}
                            <label className="text-sm font-semibold">
                                Accent color
                                <input
                                    type="color"
                                    className="mt-1 block h-10 w-full cursor-pointer rounded border border-neutral-300"
                                    value={design.accent}
                                    onChange={(e) => update('accent', e.target.value)}
                                />
                            </label>
                            <label className="text-sm font-semibold">
                                Headline size
                                <input
                                    type="range"
                                    className="mt-2 block w-full accent-red-700"
                                    min={48}
                                    max={96}
                                    value={design.fontSize}
                                    onChange={(e) => update('fontSize', Number(e.target.value))}
                                />
                            </label>
                        </div>
                    )}
                    {panel === 'Drafts' && (
                        <div>
                            <p className="text-sm text-neutral-500">
                                Editable drafts are stored in this browser for your account.
                            </p>
                            {!drafts.length && <p className="mt-3 text-sm">No saved drafts yet.</p>}
                            {drafts.map((draft) => (
                                <div key={draft.id} className="desk-row flex-wrap">
                                    <span className="min-w-0 flex-1 truncate text-sm font-semibold">
                                        {draft.design.headline || 'Untitled card'}
                                    </span>
                                    <button className="cp-btn" onClick={() => void openDraft(draft)}>
                                        Open
                                    </button>
                                    <button
                                        className="text-sm font-semibold text-red-600"
                                        onClick={() => void deleteDraft(draft)}
                                    >
                                        Delete
                                    </button>
                                </div>
                            ))}
                        </div>
                    )}
                </section>
            </div>
        </CpLayout>
    );
}
