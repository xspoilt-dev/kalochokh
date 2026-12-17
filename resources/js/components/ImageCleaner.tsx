import { Link } from '@inertiajs/react';
import { CheckCircle2, Download, ImagePlus, Save } from 'lucide-react';
import { useEffect, useState } from 'react';
import { CpLayout } from '../layouts/CpLayout';
import type { MediaAsset } from '../types/news';

const formats = ['image/png', 'image/jpeg', 'image/webp'];
const mb = 1024 * 1024;

async function clean(source: Blob, jpeg: boolean) {
    if (!formats.includes(source.type) || source.size > 25 * mb) {
        throw new Error('Choose a PNG, JPEG or WebP image up to 25 MB.');
    }
    const image = await createImageBitmap(source, { imageOrientation: 'from-image' });
    const { width, height } = image;
    const canvas = document.createElement('canvas');
    try {
        if (width * height > 32000000 || Math.max(width, height) > 16384)
            throw new Error('Choose an image up to 32 megapixels and 16,384 pixels per side.');
        canvas.width = width;
        canvas.height = height;
        const ctx = canvas.getContext('2d');
        if (!ctx) throw new Error('Your browser could not prepare the image.');
        if (jpeg) {
            ctx.fillStyle = '#fff';
            ctx.fillRect(0, 0, width, height);
        }
        ctx.drawImage(image, 0, 0);
        // Only rendered pixels go to the encoder. Never append source metadata or the original filename.
        const blob = await new Promise<Blob>((resolve, reject) =>
            canvas.toBlob(
                (result) =>
                    result ? resolve(result) : reject(new Error('Could not encode the image. Try a smaller file.')),
                jpeg ? 'image/jpeg' : 'image/png',
                0.94,
            ),
        );
        return {
            blob,
            width,
            height,
            originalSize: source.size,
            filename: 'clean-' + Date.now() + (jpeg ? '.jpg' : '.png'),
        };
    } finally {
        image.close();
        canvas.width = 0;
    }
}

function size(bytes: number) {
    return bytes >= mb ? (bytes / mb).toFixed(2) + ' MB' : Math.ceil(bytes / 1024) + ' KB';
}

export function ImageCleaner({ assets }: { assets: MediaAsset[] }) {
    const [source, setSource] = useState<Blob | null>(null);
    const [jpeg, setJpeg] = useState(false);
    const [result, setResult] = useState<Awaited<ReturnType<typeof clean>> | null>(null);
    const [preview, setPreview] = useState('');
    const [busy, setBusy] = useState(false);
    const [saved, setSaved] = useState(false);
    const [error, setError] = useState('');
    useEffect(() => {
        if (!result) return;
        const url = URL.createObjectURL(result.blob);
        setPreview(url);
        return () => URL.revokeObjectURL(url);
    }, [result]);

    async function prepare(input: Blob | MediaAsset, asJpeg: boolean) {
        setBusy(true);
        setError('');
        setSaved(false);
        setResult(null);
        setPreview('');
        setSource(null);
        setJpeg(asJpeg);
        try {
            let file: Blob;
            if (input instanceof Blob) file = input;
            else {
                const response = await fetch(input.url);
                if (!response.ok) throw new Error('Could not load the library image. Try a local file.');
                file = await response.blob();
            }
            setResult(await clean(file, asJpeg));
            setSource(file);
        } catch (e) {
            setError(e instanceof Error ? e.message : 'Could not read the image.');
        } finally {
            setBusy(false);
        }
    }

    async function save() {
        if (!result) return;
        setBusy(true);
        setError('');
        try {
            const data = new FormData();
            data.append('image', result.blob, result.filename);
            const token = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/)?.[1];
            const response = await fetch('/cp/uploads', {
                method: 'POST',
                headers: { Accept: 'application/json', 'X-XSRF-TOKEN': token ? decodeURIComponent(token) : '' },
                body: data,
            });
            if (!response.ok || !(await response.json()).id) throw new Error();
            setSaved(true);
        } catch {
            setError('Could not save to the library. Download the copy or try again.');
        } finally {
            setBusy(false);
        }
    }

    return (
        <CpLayout title="Image cleaner">
            <div className="grid items-start gap-5 xl:grid-cols-[minmax(0,1fr)_360px]">
                <section className="panel">
                    <div className="relative flex min-h-72 flex-col items-center justify-center gap-3 rounded-lg border border-dashed border-neutral-300 bg-neutral-50 p-4 text-center dark:border-neutral-700 dark:bg-neutral-950">
                        {preview && result ? (
                            <img src={preview} alt="Cleaned copy" className="max-h-[48vh] max-w-full object-contain" />
                        ) : (
                            <>
                                <ImagePlus size={32} className="text-neutral-500" />
                                <strong>Drop an image here</strong>
                                <p className="text-sm text-neutral-500">PNG, JPEG or WebP · Up to 25 MB</p>
                            </>
                        )}
                        <label className="cp-btn cursor-pointer focus-within:ring-2">
                            {result ? 'Choose another image' : 'Choose image'}
                            <input
                                type="file"
                                disabled={busy}
                                className="absolute inset-0 h-full w-full cursor-pointer opacity-0"
                                accept={formats.join(',')}
                                onChange={(e) => {
                                    const file = e.target.files?.[0];
                                    e.target.value = '';
                                    if (file) void prepare(file, file.type === 'image/jpeg');
                                }}
                            />
                        </label>
                    </div>
                    {assets.length > 0 && (
                        <details className="mt-4">
                            <summary className="cursor-pointer text-sm font-semibold">Choose from recent media</summary>
                            <div className="mt-3 grid grid-cols-3 gap-2 sm:grid-cols-5">
                                {assets.map((asset) => (
                                    <button
                                        key={asset.id}
                                        disabled={busy}
                                        title={asset.filename}
                                        onClick={() => void prepare(asset, asset.mime_type === 'image/jpeg')}
                                    >
                                        <img
                                            className="aspect-square w-full rounded object-cover"
                                            src={asset.url}
                                            loading="lazy"
                                            alt={asset.filename}
                                        />
                                    </button>
                                ))}
                            </div>
                        </details>
                    )}
                </section>
                <section className="panel space-y-4">
                    <h2>Clean copy</h2>
                    <p className="text-sm leading-relaxed">
                        Removes embedded GPS, camera details, comments and AI prompts by rebuilding the image from
                        pixels. Files stay in your browser until you save a copy.
                    </p>
                    {busy && <p role="status">Processing…</p>}
                    {error && (
                        <p role="alert" className="text-sm text-red-600">
                            {error}
                        </p>
                    )}
                    {result && source && (
                        <>
                            <p className="flex items-center gap-2 text-sm font-semibold text-emerald-700 dark:text-emerald-400">
                                <CheckCircle2 size={17} />
                                Source metadata removed
                            </p>
                            <p className="text-sm">
                                {result.width} × {result.height} px · {size(result.originalSize)} →{' '}
                                {size(result.blob.size)}
                            </p>
                            <label className="block text-sm font-semibold">
                                Output format
                                <select
                                    className="cp-input mt-1 block w-full"
                                    disabled={busy}
                                    value={jpeg ? 'jpg' : 'png'}
                                    onChange={(e) => void prepare(source, e.target.value === 'jpg')}
                                >
                                    <option value="png">PNG · Preserve transparency</option>
                                    <option value="jpg">JPEG · White background</option>
                                </select>
                            </label>
                            {preview && (
                                <a
                                    className="cp-primary w-full justify-center"
                                    href={preview}
                                    download={result.filename}
                                >
                                    <Download size={16} />
                                    Download {jpeg ? 'JPEG' : 'PNG'}
                                </a>
                            )}
                            {result.blob.size > 5 * mb ? (
                                <p className="text-sm">
                                    Library uploads are limited to 5 MB. Download the file or try JPEG.
                                </p>
                            ) : saved ? (
                                <Link className="block text-sm underline" href="/cp/media">
                                    Saved · View media library
                                </Link>
                            ) : (
                                <button
                                    disabled={busy}
                                    className="cp-btn w-full justify-center"
                                    onClick={() => void save()}
                                >
                                    <Save size={16} />
                                    Save copy to library
                                </button>
                            )}
                        </>
                    )}
                    <p className="border-t border-neutral-200 pt-4 text-xs leading-relaxed text-neutral-500 dark:border-neutral-700">
                        Exports a still image. Embedded credits and provenance are removed too. Keep the original for
                        attribution. Visible watermarks remain and AI detectors may still flag the image.
                    </p>
                </section>
            </div>
        </CpLayout>
    );
}
