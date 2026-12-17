export interface AuthUser {
    id: number;
    name: string;
    email: string;
    role: string;
}

export interface Category {
    id: number;
    name_bn: string;
    slug: string;
    description: string | null;
    color: string;
    sort_order: number;
    is_active: boolean;
    articles_count?: number;
}

export type ArticleStatus = 'draft' | 'pending_review' | 'scheduled' | 'published' | 'archived';

export interface Article {
    id: number;
    category_id: number;
    author_id: number | null;
    source_id: number | null;
    title: string;
    subtitle: string | null;
    slug: string;
    summary: string;
    tldr_points: string | null;
    body: string;
    cover_image_url: string | null;
    cover_caption: string | null;
    source_name: string | null;
    source_url: string | null;
    tags: string | null;
    meta_title: string | null;
    meta_description: string | null;
    status: ArticleStatus;
    is_breaking: boolean;
    is_featured: boolean;
    is_ai_assisted: boolean;
    draft_generation_status?: string | null;
    draft_generation_error?: string | null;
    publish_web: boolean;
    publish_telegram: boolean;
    publish_facebook: boolean;
    publish_instagram: boolean;
    publish_x: boolean;
    social_caption: string | null;
    views_count: number;
    scheduled_at: string | null;
    published_at: string | null;
    created_at: string;
    updated_at: string;
    category?: Category | null;
    author?: { id: number; name: string } | null;
}

export interface NewsSource {
    id: number;
    name: string;
    feed_url: string;
    source_type: 'rss' | 'api' | 'web' | 'manual';
    default_category_id: number | null;
    automation_mode: 'review_required' | 'auto_publish';
    is_active: boolean;
    last_fetched_at: string | null;
    last_error: string | null;
    created_at: string;
    updated_at: string;
    category?: Category | null;
}

export interface SocialDispatch {
    id: number;
    article_id: number;
    platform: 'telegram' | 'facebook' | 'instagram' | 'x';
    status: 'queued' | 'sent' | 'failed' | 'skipped';
    external_post_id: string | null;
    permalink: string | null;
    payload_preview: string | null;
    error_message: string | null;
    dispatched_at: string | null;
    created_at: string;
}

export interface MediaAsset {
    id: number;
    uploaded_by: number | null;
    filename: string;
    url: string;
    caption: string | null;
    mime_type: string;
    size_bytes: number;
    created_at: string;
    uploader?: { id: number; name: string } | null;
}

export interface StaffUser {
    id: number;
    name: string;
    email: string;
    role: 'admin' | 'editor' | 'reporter' | 'reader';
    created_at: string;
}

export interface PaginationLink {
    url: string | null;
    label: string;
    active: boolean;
}

export interface Paginated<T> {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    prev_page_url: string | null;
    next_page_url: string | null;
    links: PaginationLink[];
}

export interface SharedPageProps {
    name: string;
    status?: string | null;
    auth?: {
        user: AuthUser | null;
    };
    navCategories?: Category[];
    breakingNews?: Article[];
    siteSettings?: Record<string, string>;
    [key: string]: unknown;
}
