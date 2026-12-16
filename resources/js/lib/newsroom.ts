const dhaka = new Intl.DateTimeFormat('en-GB', {
    timeZone: 'Asia/Dhaka',
    dateStyle: 'medium',
    timeStyle: 'short',
    hour12: true,
});
const relative = new Intl.RelativeTimeFormat('en', { numeric: 'auto' });

export function dhakaTime(value: string | null) {
    if (!value || !Number.isFinite(Date.parse(value))) return 'Time not set';
    return dhaka.format(new Date(value));
}

export function relativeTime(value: string | null) {
    if (!value || !Number.isFinite(Date.parse(value))) return 'Unknown time';
    const seconds = (Date.parse(value) - Date.now()) / 1000;
    const duration = Math.abs(seconds);
    if (duration < 60) return 'Just now';
    if (duration < 3600) return relative.format(Math.trunc(seconds / 60), 'minute');
    if (duration < 86400) return relative.format(Math.trunc(seconds / 3600), 'hour');
    if (duration < 604800) return relative.format(Math.trunc(seconds / 86400), 'day');
    return dhakaTime(value);
}
