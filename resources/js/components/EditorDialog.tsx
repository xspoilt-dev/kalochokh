import { X } from 'lucide-react';
import { useLayoutEffect, useRef, type ReactNode } from 'react';

export function EditorDialog({
    label,
    onClose,
    children,
}: {
    label: string;
    onClose: () => void;
    children: ReactNode;
}) {
    const ref = useRef<HTMLDialogElement>(null);
    useLayoutEffect(() => {
        const dialog = ref.current!;
        dialog.showModal();
        return () => dialog.close();
    }, []);
    return (
        <dialog
            ref={ref}
            aria-label={label}
            onCancel={onClose}
            className="m-auto max-h-[90dvh] w-[calc(100%-2rem)] max-w-lg overflow-y-auto overscroll-contain rounded-xl bg-white p-6 text-neutral-900 shadow-xl backdrop:bg-black/45 dark:bg-neutral-900 dark:text-white"
        >
            <button type="button" className="tool absolute top-3 right-3" aria-label="Close editor" onClick={onClose}>
                <X size={18} />
            </button>
            {children}
        </dialog>
    );
}
