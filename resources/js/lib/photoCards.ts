export type CardTemplate = 'brand' | 'headline' | 'split' | 'frame';
export type CardFormat = 'portrait' | 'portraitHD' | 'square' | 'story' | 'wide' | 'social';

export interface CardDesign {
    template: CardTemplate;
    format: CardFormat;
    headline: string;
    description: string;
    label: string;
    credit: string;
    tagline: string;
    website: string;
    brandName: string;
    accent: string;
    logo: 'full' | 'mark';
    fontSize: number;
    zoom: number;
    focusX: number;
    focusY: number;
}

export const cardFormats = {
    portrait: { width: 1080, height: 1350, label: 'Facebook / Instagram feed · 4:5 · 1080 × 1350' },
    portraitHD: { width: 1440, height: 1800, label: 'Feed portrait HD · 4:5 · 1440 × 1800' },
    square: { width: 1080, height: 1080, label: 'Facebook / Instagram square · 1:1 · 1080 × 1080' },
    story: { width: 1080, height: 1920, label: 'Facebook / Instagram story · 9:16 · 1080 × 1920' },
    wide: { width: 1600, height: 900, label: 'Landscape · 16:9 · 1600 × 900' },
    social: { width: 1200, height: 630, label: 'Facebook link landscape · 1200 × 630' },
};

export const cardTemplates: { id: CardTemplate; name: string; description: string }[] = [
    { id: 'brand', name: 'Branded news', description: 'Logo, photo, headline and footer' },
    { id: 'headline', name: 'Headline', description: 'Full photo with a dark gradient' },
    { id: 'split', name: 'Editorial split', description: 'Photo beside a light text panel' },
    { id: 'frame', name: 'Photo frame', description: 'Wide photo with a caption panel' },
];

export const defaultCard: CardDesign = {
    template: 'brand',
    format: 'portrait',
    headline: 'এখানে সংবাদের শিরোনাম লিখুন',
    description: '',
    label: 'জাতীয়',
    credit: '',
    tagline: 'সত্যের পাশে, সবসময়',
    website: 'kalochokh.com',
    brandName: 'KALOCHOKH',
    accent: '#ce121e',
    logo: 'full',
    fontSize: 88,
    zoom: 1,
    focusX: 50,
    focusY: 50,
};

const font = '"Noto Sans Bengali Variable", "Noto Sans Bengali", Arial, sans-serif';

function coverImage(
    ctx: CanvasRenderingContext2D,
    image: HTMLImageElement,
    x: number,
    y: number,
    width: number,
    height: number,
    design: CardDesign,
) {
    const scale = Math.max(width / image.naturalWidth, height / image.naturalHeight) * design.zoom;
    const w = image.naturalWidth * scale;
    const h = image.naturalHeight * scale;
    ctx.save();
    ctx.beginPath();
    ctx.rect(x, y, width, height);
    ctx.clip();
    ctx.drawImage(image, x - ((w - width) * design.focusX) / 100, y - ((h - height) * design.focusY) / 100, w, h);
    ctx.restore();
}

function photoPlaceholder(
    ctx: CanvasRenderingContext2D,
    x: number,
    y: number,
    width: number,
    height: number,
    light = false,
) {
    const gradient = ctx.createLinearGradient(x, y, x + width, y + height);
    gradient.addColorStop(0, light ? '#e5e5e5' : '#394653');
    gradient.addColorStop(1, light ? '#e5e5e5' : '#1e2630');
    ctx.fillStyle = gradient;
    ctx.fillRect(x, y, width, height);
    ctx.fillStyle = light ? '#747474' : '#aeb9c5';
    ctx.font = '700 30px Arial, sans-serif';
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText(light ? 'NEWS PHOTO' : 'Photo area', x + width / 2, y + height / 2);
    ctx.textAlign = 'left';
}

function lines(ctx: CanvasRenderingContext2D, text: string, width: number): string[] {
    const result: string[] = [];
    for (const paragraph of text.split('\n')) {
        let line = '';
        for (const word of paragraph.trim().split(/\s+/).filter(Boolean)) {
            const next = line ? line + ' ' + word : word;
            if (line && ctx.measureText(next).width > width) {
                result.push(line);
                line = word;
            } else line = next;
        }
        if (line) result.push(line);
    }
    return result;
}

function textBlock(
    ctx: CanvasRenderingContext2D,
    text: string,
    x: number,
    y: number,
    width: number,
    height: number,
    size: number,
    weight: number,
    color: string,
): number {
    if (!text.trim()) return 0;
    let wrapped: string[] = [];
    let lineHeight = 0;
    for (; size >= 24; size -= 2) {
        ctx.font = `${weight} ${size}px ${font}`;
        wrapped = lines(ctx, text, width);
        lineHeight = size * 1.32;
        if (wrapped.length * lineHeight <= height && wrapped.every((line) => ctx.measureText(line).width <= width))
            break;
    }
    const count = Math.max(1, Math.floor(height / lineHeight));
    if (wrapped.length > count) {
        wrapped = wrapped.slice(0, count);
        wrapped[count - 1] += '…';
    }
    ctx.fillStyle = color;
    ctx.textBaseline = 'top';
    wrapped.forEach((line, i) => ctx.fillText(line, x, y + i * lineHeight, width));
    return wrapped.length * lineHeight;
}

function brand(ctx: CanvasRenderingContext2D, logo: HTMLImageElement | null, x: number, y: number, mark: boolean) {
    if (!logo) return;
    const width = mark ? 88 : 250;
    const height = mark ? 88 : 78;
    ctx.fillStyle = '#ffffff';
    ctx.fillRect(x, y, width, height);
    const scale = Math.min((width - 20) / logo.naturalWidth, (height - 16) / logo.naturalHeight);
    const w = logo.naturalWidth * scale;
    const h = logo.naturalHeight * scale;
    ctx.drawImage(logo, x + (width - w) / 2, y + (height - h) / 2, w, h);
}

function label(ctx: CanvasRenderingContext2D, text: string, x: number, y: number, accent: string) {
    if (!text.trim()) return;
    ctx.font = `700 29px ${font}`;
    const width = Math.min(420, ctx.measureText(text).width + 36);
    ctx.fillStyle = accent;
    ctx.fillRect(x, y, width, 52);
    ctx.fillStyle = '#ffffff';
    ctx.textBaseline = 'middle';
    ctx.fillText(text, x + 18, y + 26, width - 36);
}

function fittedImage(
    ctx: CanvasRenderingContext2D,
    image: HTMLImageElement,
    x: number,
    y: number,
    width: number,
    height: number,
) {
    const scale = Math.min(width / image.naturalWidth, height / image.naturalHeight);
    const w = image.naturalWidth * scale;
    const h = image.naturalHeight * scale;
    ctx.drawImage(image, x + (width - w) / 2, y + (height - h) / 2, w, h);
}

function brandedCard(
    ctx: CanvasRenderingContext2D,
    h: number,
    design: CardDesign,
    photo: HTMLImageElement | null,
    logo: HTMLImageElement | null,
) {
    const story = design.format === 'story';
    const safeTop = story ? h * 0.14 : 0;
    const safeBottom = story ? h * 0.2 : 0;
    const contentHeight = h - safeTop - safeBottom;
    const header = Math.min(150, contentHeight * 0.15);
    const footer = Math.min(94, contentHeight * 0.09);
    const footerY = h - safeBottom - footer;
    const landscape = h < 850;
    ctx.fillStyle = '#f8f8f7';
    ctx.fillRect(0, 0, 1080, h);
    ctx.fillStyle = design.accent;
    ctx.fillRect(0, safeTop, 1080, 10);
    if (logo) fittedImage(ctx, logo, 34, safeTop + 16, design.logo === 'mark' ? header - 26 : 350, header - 28);
    if (design.tagline.trim()) {
        ctx.font = `700 ${Math.min(34, header * 0.28)}px ${font}`;
        ctx.fillStyle = '#18191c';
        ctx.textAlign = 'right';
        ctx.textBaseline = 'middle';
        ctx.fillText(design.tagline, 1040, safeTop + header / 2 + 4, 620);
        ctx.textAlign = 'left';
    }
    const photoY = safeTop + header;
    const photoWidth = landscape ? 540 : 1080;
    const photoHeight = landscape ? footerY - photoY : contentHeight * 0.51;
    const photoX = landscape ? 540 : 0;
    if (photo) coverImage(ctx, photo, photoX, photoY, photoWidth, photoHeight, design);
    else photoPlaceholder(ctx, photoX, photoY, photoWidth, photoHeight, true);
    ctx.fillStyle = design.accent;
    if (landscape) ctx.fillRect(532, photoY, 8, photoHeight);
    else ctx.fillRect(0, photoY + photoHeight, 1080, 9);
    const x = 38;
    const y = landscape ? photoY + 25 : photoY + photoHeight + 30;
    const textWidth = landscape ? 470 : 1004;
    label(ctx, design.label, x, y, design.accent);
    const titleY = y + (design.label.trim() ? 68 : 0);
    const creditHeight = design.credit.trim() ? 38 : 0;
    const descriptionHeight = design.description.trim() ? Math.min(95, (footerY - titleY) * 0.26) : 0;
    const titleHeight = Math.max(30, footerY - titleY - creditHeight - descriptionHeight - 20);
    const used = textBlock(ctx, design.headline, x, titleY, textWidth, titleHeight, design.fontSize, 800, '#17181b');
    textBlock(ctx, design.description, x, titleY + used + 8, textWidth, descriptionHeight, 32, 500, '#45474b');
    textBlock(ctx, design.credit, x, footerY - creditHeight - 8, textWidth, creditHeight, 24, 500, '#55575c');
    ctx.fillStyle = '#141414';
    ctx.fillRect(0, footerY, 1080, h - footerY);
    ctx.fillStyle = design.accent;
    ctx.fillRect(0, footerY, 12, h - footerY);
    ctx.fillStyle = '#ffffff';
    ctx.textBaseline = 'middle';
    ctx.font = `700 ${Math.min(34, footer * 0.4)}px ${font}`;
    ctx.fillText(design.website, 38, footerY + footer / 2, 500);
    ctx.textAlign = 'right';
    ctx.font = `700 ${Math.min(27, footer * 0.32)}px ${font}`;
    ctx.fillText(design.brandName, 1040, footerY + footer / 2, 420);
    ctx.textAlign = 'left';
}

export function drawCard(
    canvas: HTMLCanvasElement,
    design: CardDesign,
    photo: HTMLImageElement | null,
    logo: HTMLImageElement | null,
) {
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    const { width, height } = cardFormats[design.format];
    canvas.width = width;
    canvas.height = height;
    if (design.template === 'brand') {
        const h = (height / width) * 1080;
        ctx.scale(width / 1080, width / 1080);
        brandedCard(ctx, h, design, photo, logo);
        return;
    }
    if (height >= width && design.template !== 'headline') {
        const h = (height / width) * 1080;
        ctx.scale(width / 1080, width / 1080);
        const photoHeight = h * (design.template === 'split' ? 0.52 : 0.62);
        ctx.fillStyle = '#f6f3ed';
        ctx.fillRect(0, 0, 1080, h);
        if (photo) coverImage(ctx, photo, 0, 0, 1080, photoHeight, design);
        else photoPlaceholder(ctx, 0, 0, 1080, photoHeight);
        brand(ctx, logo, 36, 30, design.logo === 'mark');
        ctx.fillStyle = design.accent;
        ctx.fillRect(0, photoHeight, 1080, 9);
        label(ctx, design.label, 38, photoHeight + 25, design.accent);
        const y = photoHeight + (design.label.trim() ? 94 : 28);
        const extra = (design.description.trim() ? 80 : 0) + (design.credit.trim() ? 38 : 0);
        const used = textBlock(ctx, design.headline, 38, y, 1004, h - y - extra - 30, design.fontSize, 800, '#17181b');
        textBlock(ctx, design.description, 38, y + used + 8, 1004, 75, 30, 500, '#45474b');
        textBlock(ctx, design.credit, 38, h - 36, 1004, 34, 24, 500, '#55575c');
        return;
    }
    const h = (height / width) * 1600;
    ctx.scale(width / 1600, width / 1600);
    ctx.fillStyle = '#252932';
    ctx.fillRect(0, 0, 1600, h);
    const mark = design.logo === 'mark';
    if (design.template === 'headline') {
        if (photo) coverImage(ctx, photo, 0, 0, 1600, h, design);
        else photoPlaceholder(ctx, 0, 0, 1600, h);
        const gradient = ctx.createLinearGradient(0, h * 0.16, 0, h);
        gradient.addColorStop(0, 'rgba(8,12,18,0.05)');
        gradient.addColorStop(0.48, 'rgba(8,12,18,0.48)');
        gradient.addColorStop(1, 'rgba(8,12,18,0.97)');
        ctx.fillStyle = gradient;
        ctx.fillRect(0, 0, 1600, h);
        brand(ctx, logo, 64, 48, mark);
        const descHeight = design.description.trim() ? 100 : 0;
        const creditHeight = design.credit.trim() ? 45 : 0;
        const bottom = h - 48 - creditHeight;
        const titleHeight = Math.min(330, h * 0.42);
        const titleY = bottom - descHeight - titleHeight;
        label(ctx, design.label, 64, titleY - 68, design.accent);
        textBlock(ctx, design.headline, 64, titleY, 1472, titleHeight, design.fontSize, 800, '#ffffff');
        textBlock(ctx, design.description, 64, bottom - descHeight + 4, 1400, descHeight, 34, 500, '#e7e9ed');
        textBlock(ctx, design.credit, 64, h - 48, 1450, 42, 25, 500, '#e7e9ed');
    } else if (design.template === 'split') {
        ctx.fillStyle = '#f6f3ed';
        ctx.fillRect(0, 0, 750, h);
        if (photo) coverImage(ctx, photo, 750, 0, 850, h, design);
        else photoPlaceholder(ctx, 750, 0, 850, h);
        ctx.fillStyle = design.accent;
        ctx.fillRect(0, 0, 750, 14);
        brand(ctx, logo, 56, 46, mark);
        label(ctx, design.label, 56, 160, design.accent);
        const titleHeight = h * 0.47;
        const used = textBlock(ctx, design.headline, 56, 232, 638, titleHeight, design.fontSize * 0.86, 800, '#14161b');
        textBlock(ctx, design.description, 56, 248 + used, 638, Math.max(48, h - 320 - used), 30, 500, '#44464b');
        textBlock(ctx, design.credit, 56, h - 44, 638, 40, 23, 500, '#55575c');
    } else {
        const photoHeight = h * 0.57;
        ctx.fillStyle = '#f6f3ed';
        ctx.fillRect(0, 0, 1600, h);
        if (photo) coverImage(ctx, photo, 0, 0, 1600, photoHeight, design);
        else photoPlaceholder(ctx, 0, 0, 1600, photoHeight);
        brand(ctx, logo, 56, 40, mark);
        ctx.fillStyle = design.accent;
        ctx.fillRect(0, photoHeight, 1600, 10);
        label(ctx, design.label, 56, photoHeight + 24, design.accent);
        const titleY = photoHeight + 88;
        const available = h - titleY - (design.credit ? 38 : 16);
        const descHeight = design.description ? Math.min(72, available * 0.28) : 0;
        textBlock(
            ctx,
            design.headline,
            56,
            titleY,
            1488,
            available - descHeight,
            design.fontSize * 0.85,
            800,
            '#14161b',
        );
        textBlock(
            ctx,
            design.description,
            56,
            h - (design.credit ? 38 : 16) - descHeight,
            1488,
            descHeight,
            28,
            500,
            '#44464b',
        );
        textBlock(ctx, design.credit, 56, h - 36, 1488, 34, 22, 500, '#55575c');
    }
}
