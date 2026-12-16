const BN_DIGITS = ['০', '১', '২', '৩', '৪', '৫', '৬', '৭', '৮', '৯'];

const BN_MONTHS = [
    'জানুয়ারি',
    'ফেব্রুয়ারি',
    'মার্চ',
    'এপ্রিল',
    'মে',
    'জুন',
    'জুলাই',
    'আগস্ট',
    'সেপ্টেম্বর',
    'অক্টোবর',
    'নভেম্বর',
    'ডিসেম্বর',
];

const BN_DAYS = ['রবিবার', 'সোমবার', 'মঙ্গলবার', 'বুধবার', 'বৃহস্পতিবার', 'শুক্রবার', 'শনিবার'];

export function toBanglaDigits(value: number | string): string {
    return String(value).replace(/\d/g, (digit) => BN_DIGITS[Number(digit)] ?? digit);
}

export function formatBanglaDate(isoString: string | null | undefined, withTime = false): string {
    if (!isoString) {
        return '';
    }

    const date = new Date(isoString);
    if (Number.isNaN(date.getTime())) {
        return '';
    }

    const day = toBanglaDigits(date.getDate());
    const month = BN_MONTHS[date.getMonth()] ?? '';
    const year = toBanglaDigits(date.getFullYear());

    if (!withTime) {
        return `${day} ${month} ${year}`;
    }

    const hours = date.getHours();
    const minutes = String(date.getMinutes()).padStart(2, '0');
    const period = hours >= 12 ? 'অপরাহ্ণ' : 'পূর্বাহ্ণ';
    const hour12 = hours % 12 === 0 ? 12 : hours % 12;

    return `${day} ${month} ${year}, ${toBanglaDigits(hour12)}:${toBanglaDigits(minutes)} ${period}`;
}

export function formatBanglaFullDate(isoString?: string): string {
    const date = isoString ? new Date(isoString) : new Date();
    if (Number.isNaN(date.getTime())) {
        return '';
    }

    const weekday = BN_DAYS[date.getDay()] ?? '';
    const day = toBanglaDigits(date.getDate());
    const month = BN_MONTHS[date.getMonth()] ?? '';
    const year = toBanglaDigits(date.getFullYear());

    return `${weekday}, ${day} ${month} ${year}`;
}

export function formatRelativeBanglaTime(isoString: string | null | undefined): string {
    if (!isoString) {
        return 'এখনই';
    }

    const date = new Date(isoString);
    if (Number.isNaN(date.getTime())) {
        return '';
    }

    const diffSeconds = Math.max(0, Math.floor((Date.now() - date.getTime()) / 1000));
    if (diffSeconds < 60) {
        return 'এইমাত্র';
    }

    const diffMinutes = Math.floor(diffSeconds / 60);
    if (diffMinutes < 60) {
        return `${toBanglaDigits(diffMinutes)} মিনিট আগে`;
    }

    const diffHours = Math.floor(diffMinutes / 60);
    if (diffHours < 24) {
        return `${toBanglaDigits(diffHours)} ঘণ্টা আগে`;
    }

    const diffDays = Math.floor(diffHours / 24);
    if (diffDays <= 7) {
        return `${toBanglaDigits(diffDays)} দিন আগে`;
    }

    return formatBanglaDate(isoString);
}

export function estimateReadingTimeBangla(text: string): string {
    const words = text
        .replace(/<[^>]*>/g, ' ')
        .trim()
        .split(/\s+/)
        .filter(Boolean).length;
    const minutes = Math.max(1, Math.ceil(words / 180));
    return `${toBanglaDigits(minutes)} মিনিট পাঠ`;
}

export function parseTldrPoints(raw: string | null | undefined): string[] {
    if (!raw) {
        return [];
    }

    try {
        const parsed = JSON.parse(raw) as unknown;
        if (Array.isArray(parsed)) {
            return parsed.filter((item): item is string => typeof item === 'string' && item.trim().length > 0);
        }
    } catch {
        return raw
            .split('\n')
            .map((line) => line.trim())
            .filter(Boolean);
    }

    return [];
}

export function dhakaTime(value: string | null) {
    return value
        ? new Date(value).toLocaleString('bn-BD', { timeZone: 'Asia/Dhaka', dateStyle: 'medium', timeStyle: 'short' })
        : 'সময় নির্ধারণ করুন';
}
