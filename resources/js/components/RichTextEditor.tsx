import {
    Bold,
    Italic,
    Underline as UnderlineIcon,
    Heading2,
    Heading3,
    List,
    ListOrdered,
    Quote,
    Minus,
    Link2,
    ImagePlus,
    Upload,
    Undo2,
    Redo2,
    ListChecks,
} from 'lucide-react';
import Image from '@tiptap/extension-image';
import Link from '@tiptap/extension-link';
import Placeholder from '@tiptap/extension-placeholder';
import Underline from '@tiptap/extension-underline';
import { EditorContent, useEditor, type Editor } from '@tiptap/react';
import StarterKit from '@tiptap/starter-kit';
import { type ChangeEvent, useEffect, useRef, useState } from 'react';
import { useDialogs } from './Dialogs';

function validateUrl(value: string, allowLink = false): string | undefined {
    const trimmed = value.trim();
    if (allowLink && (!trimmed || (trimmed.startsWith('/') && !trimmed.startsWith('//')))) return;
    try {
        const url = new URL(trimmed);
        if (url.protocol === 'https:' || url.protocol === 'http:' || (allowLink && url.protocol === 'mailto:')) return;
    } catch {
        // Show the validation message below the field.
    }
    return 'Enter a valid ' + (allowLink ? 'web, email or relative' : 'HTTP or HTTPS') + ' URL.';
}

function normalizeInitialHtml(raw: string): string {
    const trimmed = raw.trim();
    if (!trimmed) {
        return '';
    }
    if (/<[a-z][\s\S]*>/i.test(trimmed)) {
        return trimmed;
    }
    return trimmed
        .split(/\n{2,}/)
        .map((p) => `<p>${p.trim().replace(/\n/g, '<br />')}</p>`)
        .join('');
}

function stripHtmlForStats(html: string): string {
    return html
        .replace(/<[^>]*>/g, ' ')
        .replace(/\s+/g, ' ')
        .trim();
}

function getXsrfToken(): string {
    if (typeof document === 'undefined') {
        return '';
    }
    const match = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/);
    return match ? decodeURIComponent(match[1]) : '';
}

export function RichTextEditor({
    value,
    onChange,
    assistant,
}: {
    value: string;
    onChange: (html: string) => void;
    assistant?: (editor: Editor) => React.ReactNode;
}) {
    const dialogs = useDialogs();
    const [sourceMode, setSourceMode] = useState(false);
    const [uploadingInline, setUploadingInline] = useState(false);
    const fileInputRef = useRef<HTMLInputElement>(null);

    const editor = useEditor({
        immediatelyRender: false,
        shouldRerenderOnTransaction: true,
        extensions: [
            StarterKit.configure({
                heading: { levels: [2, 3] },
                link: false,
                underline: false,
            }),
            Underline,
            Link.configure({
                openOnClick: false,
                HTMLAttributes: {
                    rel: 'noopener noreferrer',
                    target: '_blank',
                },
            }),
            Image.configure({
                HTMLAttributes: {
                    class: 'rounded-xl max-w-full h-auto my-4',
                },
            }),
            Placeholder.configure({
                placeholder: 'Write your article here. Use the toolbar to format text, add links or insert images.',
            }),
        ],
        content: normalizeInitialHtml(value),
        editorProps: {
            attributes: {
                class: 'article-prose min-h-[340px] max-w-none px-5 py-6 sm:px-8 text-[18px] leading-[1.9] text-neutral-900 focus:outline-none dark:text-neutral-100',
            },
        },
        onUpdate: ({ editor: inst }) => {
            onChange(inst.getHTML());
        },
    });

    useEffect(() => {
        if (!editor || sourceMode) {
            return;
        }
        const normalized = normalizeInitialHtml(value);
        if (editor.getHTML() !== normalized) {
            editor.commands.setContent(normalized, { emitUpdate: false });
        }
    }, [editor, value, sourceMode]);

    const plainText = stripHtmlForStats(value);
    const wordCount = plainText.split(/\s+/).filter(Boolean).length;

    const addLink = async () => {
        if (!editor || typeof window === 'undefined') {
            return;
        }
        const prev = editor.getAttributes('link').href as string | undefined;
        const url = await dialogs.prompt({
            title: 'Edit link',
            label: 'Link URL',
            initialValue: prev ?? 'https://',
            description: 'Leave the URL blank to remove the link.',
            confirmLabel: 'Apply link',
            validate: (value) => validateUrl(value, true),
        });
        if (url === null) {
            return;
        }
        if (url.trim() === '') {
            editor.chain().focus().extendMarkRange('link').unsetLink().run();
            return;
        }
        editor.chain().focus().extendMarkRange('link').setLink({ href: url.trim() }).run();
    };

    const insertImageByUrl = async () => {
        if (!editor || typeof window === 'undefined') {
            return;
        }
        const url = await dialogs.prompt({
            title: 'Insert image',
            label: 'Image URL',
            initialValue: 'https://',
            confirmLabel: 'Insert image',
            validate: (value) => validateUrl(value),
        });
        if (url && url.trim()) {
            editor.chain().focus().setImage({ src: url.trim() }).run();
        }
    };

    const handleInlineUpload = async (e: ChangeEvent<HTMLInputElement>) => {
        const file = e.target.files?.[0];
        if (!file || !editor) {
            return;
        }
        setUploadingInline(true);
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
            if (res.ok) {
                const json = (await res.json()) as { url: string };
                editor.chain().focus().setImage({ src: json.url }).run();
            }
        } finally {
            setUploadingInline(false);
            e.target.value = '';
        }
    };

    const toggleSourceMode = () => {
        if (sourceMode && editor) {
            editor.commands.setContent(normalizeInitialHtml(value));
        }
        setSourceMode((prev) => !prev);
    };

    const tools = editor
        ? [
              {
                  label: 'Heading 2',
                  icon: Heading2,
                  active: editor.isActive('heading', { level: 2 }),
                  run: () => editor.chain().focus().toggleHeading({ level: 2 }).run(),
              },
              {
                  label: 'Heading 3',
                  icon: Heading3,
                  active: editor.isActive('heading', { level: 3 }),
                  run: () => editor.chain().focus().toggleHeading({ level: 3 }).run(),
              },
              {
                  label: 'Bold',
                  icon: Bold,
                  active: editor.isActive('bold'),
                  run: () => editor.chain().focus().toggleBold().run(),
              },
              {
                  label: 'Italic',
                  icon: Italic,
                  active: editor.isActive('italic'),
                  run: () => editor.chain().focus().toggleItalic().run(),
              },
              {
                  label: 'Underline',
                  icon: UnderlineIcon,
                  active: editor.isActive('underline'),
                  run: () => editor.chain().focus().toggleUnderline().run(),
              },
              {
                  label: 'Bullet list',
                  icon: List,
                  active: editor.isActive('bulletList'),
                  run: () => editor.chain().focus().toggleBulletList().run(),
              },
              {
                  label: 'Numbered list',
                  icon: ListOrdered,
                  active: editor.isActive('orderedList'),
                  run: () => editor.chain().focus().toggleOrderedList().run(),
              },
              {
                  label: 'Quote',
                  icon: Quote,
                  active: editor.isActive('blockquote'),
                  run: () => editor.chain().focus().toggleBlockquote().run(),
              },
              { label: 'Divider', icon: Minus, run: () => editor.chain().focus().setHorizontalRule().run() },
              { label: 'Link', icon: Link2, active: editor.isActive('link'), run: addLink },
              { label: 'Image URL', icon: ImagePlus, run: insertImageByUrl },
              {
                  label: 'Upload image',
                  icon: Upload,
                  disabled: uploadingInline,
                  run: () => fileInputRef.current?.click(),
              },
              {
                  label: 'Undo',
                  icon: Undo2,
                  disabled: !editor.can().undo(),
                  run: () => editor.chain().focus().undo().run(),
              },
              {
                  label: 'Redo',
                  icon: Redo2,
                  disabled: !editor.can().redo(),
                  run: () => editor.chain().focus().redo().run(),
              },
          ]
        : [];
    function insertPoints() {
        if (!editor) return;
        const { from, to } = editor.state.selection;
        const lines = editor.state.doc
            .textBetween(from, to, '\n')
            .split('\n')
            .map((s) => s.trim())
            .filter(Boolean);
        if (!lines.length) lines.push('এখানে মূল তথ্য লিখুন');
        editor
            .chain()
            .focus()
            .insertContent({
                type: 'blockquote',
                content: [
                    { type: 'paragraph', content: [{ type: 'text', marks: [{ type: 'bold' }], text: 'মূল তথ্য' }] },
                    {
                        type: 'bulletList',
                        content: lines.map((text) => ({
                            type: 'listItem',
                            content: [{ type: 'paragraph', content: [{ type: 'text', text }] }],
                        })),
                    },
                ],
            })
            .run();
    }
    return (
        <div className="overflow-hidden rounded-xl border border-neutral-300 bg-white dark:border-neutral-700 dark:bg-neutral-900">
            {!sourceMode && editor && assistant?.(editor)}
            {/* Editorial Formatting Toolbar */}
            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-neutral-200 bg-neutral-50 px-3 py-2 dark:border-neutral-800 dark:bg-neutral-950">
                <div className="flex flex-wrap items-center gap-1">
                    {!sourceMode && editor && (
                        <>
                            {tools.map(({ label, icon: Icon, disabled, active, run }) => (
                                <button
                                    type="button"
                                    key={label}
                                    title={label}
                                    aria-label={label}
                                    aria-pressed={active}
                                    disabled={disabled}
                                    onClick={() => void run()}
                                    className="rounded-md p-2 text-neutral-600 hover:bg-neutral-200 disabled:opacity-30 aria-pressed:bg-red-100 aria-pressed:text-red-800 dark:text-neutral-300 dark:hover:bg-neutral-800"
                                >
                                    <Icon size={17} />
                                </button>
                            ))}
                            <button
                                type="button"
                                onClick={insertPoints}
                                className="inline-flex items-center gap-1.5 rounded-md border border-red-200 px-2.5 py-1.5 text-xs font-semibold text-red-700 dark:text-red-300"
                            >
                                <ListChecks size={16} />
                                Key points
                            </button>
                            <input
                                ref={fileInputRef}
                                type="file"
                                accept="image/*"
                                className="hidden"
                                onChange={handleInlineUpload}
                            />
                        </>
                    )}
                </div>

                <button
                    type="button"
                    onClick={toggleSourceMode}
                    className={`rounded-lg border px-2.5 py-1 text-[11px] font-bold ${
                        sourceMode
                            ? 'border-[#E10600] bg-[#E10600] text-white'
                            : 'border-neutral-300 bg-white text-neutral-700 dark:border-neutral-700 dark:bg-neutral-900 dark:text-neutral-300'
                    }`}
                >
                    {sourceMode ? 'Visual editor' : '</> HTML'}
                </button>
            </div>

            {sourceMode ? (
                <textarea
                    aria-label="Article HTML source"
                    rows={15}
                    value={value}
                    onChange={(e) => onChange(e.target.value)}
                    className="w-full bg-neutral-950 p-4 font-mono text-xs leading-relaxed text-emerald-300 focus:outline-none"
                />
            ) : (
                <EditorContent editor={editor} />
            )}

            <div className="flex items-center justify-between border-t border-neutral-100 bg-neutral-50/60 px-3.5 py-1.5 text-[11px] text-neutral-500 dark:border-neutral-800 dark:bg-neutral-950/60">
                <span>Select paragraphs to turn them into key points.</span>
                <span>
                    {wordCount} words • {Math.max(1, Math.ceil(wordCount / 180))} min read
                </span>
            </div>
        </div>
    );
}
