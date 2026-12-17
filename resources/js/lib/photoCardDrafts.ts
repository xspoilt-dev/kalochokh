import type { CardDesign } from './photoCards';

export interface PhotoCardDraft {
    id: string;
    design: CardDesign;
    image: Blob | null;
    imageUrl: string | null;
    updatedAt: number;
}

function openDrafts(userId: number): Promise<IDBDatabase> {
    return new Promise((resolve, reject) => {
        const request = indexedDB.open('kalochokh-photo-cards-' + userId, 1);
        request.onupgradeneeded = () => request.result.createObjectStore('drafts', { keyPath: 'id' });
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error ?? new Error('Draft storage is unavailable.'));
    });
}

export async function cardDrafts(
    userId: number,
    action: { type: 'list' } | { type: 'save'; draft: PhotoCardDraft } | { type: 'delete'; id: string },
): Promise<PhotoCardDraft[]> {
    const db = await openDrafts(userId);
    return new Promise((resolve, reject) => {
        const transaction = db.transaction('drafts', action.type === 'list' ? 'readonly' : 'readwrite');
        const store = transaction.objectStore('drafts');
        if (action.type === 'save') store.put(action.draft);
        if (action.type === 'delete') store.delete(action.id);
        const request = store.getAll();
        transaction.oncomplete = () => {
            db.close();
            resolve((request.result as PhotoCardDraft[]).sort((a, b) => b.updatedAt - a.updatedAt));
        };
        transaction.onerror = () => {
            db.close();
            reject(transaction.error ?? new Error('Could not access card drafts.'));
        };
        transaction.onabort = () => {
            db.close();
            reject(transaction.error ?? new Error('Could not access card drafts.'));
        };
    });
}
