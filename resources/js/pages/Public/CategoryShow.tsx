import { PublicLayout } from '../../layouts/PublicLayout';
import { StoryList } from '../../components/StoryList';
import type { Article, Category, Paginated } from '../../types/news';

export default function CategoryShow({ category, articles }: { category: Category; articles: Paginated<Article> }) {
    return (
        <PublicLayout activeCategorySlug={category.slug}>
            <div className="mx-auto max-w-5xl">
                <h1 className="border-b pb-4 font-serif text-4xl font-bold">{category.name_bn}</h1>
                {category.description && <p className="mt-3 text-lg">{category.description}</p>}
                <StoryList articles={articles} />
            </div>
        </PublicLayout>
    );
}
