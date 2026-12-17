use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Article, ArticleStatus, AutomationMode, Category, NewsSource, SourceType, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let admin = match User::query()
        .filter(User::email.eq("admin@kalochokh.com"))
        .first()
        .await?
    {
        Some(user) => user,
        None => {
            create!(User {
                name: "কালোচোখ সম্পাদক",
                email: "admin@kalochokh.com",
                email_verified_at: laravel::now(),
                password: "password",
                role: "admin",
            })
            .await?
        }
    };

    if Category::query().count().await? > 0 {
        return Ok(());
    }

    let categories_spec = [
        ("জাতীয়", "national", "বাংলাদেশের সর্বশেষ জাতীয় সংবাদ ও নীতিমালা", "#E10600", 1),
        ("রাজনীতি", "politics", "রাজনৈতিক বিশ্লেষণ, নির্বাচন ও সংসদ", "#B91C1C", 2),
        ("অর্থনীতি", "economy", "ব্যবসা, ব্যাংকিং, শেয়ারবাজার ও বাণিজ্য", "#047857", 3),
        ("বিশ্ব", "world", "আন্তর্জাতিক রাজনীতি ও বিশ্ব সংবাদ", "#1D4ED8", 4),
        ("খেলা", "sports", "ক্রিকেট, ফুটবল ও ক্রীড়াঙ্গনের খবর", "#D97706", 5),
        ("প্রযুক্তি", "tech", "এআই, স্টার্টআপ, সাইবার ও উদ্ভাবন", "#7C3AED", 6),
        ("বিনোদন", "entertainment", "চলচ্চিত্র, সংগীত ও সংস্কৃতি", "#DB2777", 7),
        ("মতামত", "opinion", "সম্পাদকীয় ও বিশেষজ্ঞ কলাম", "#374151", 8),
    ];

    let mut category_ids = Vec::with_capacity(categories_spec.len());
    for (name_bn, slug, description, color, sort_order) in categories_spec {
        let cat = create!(Category {
            name_bn,
            slug,
            description: Some(description.to_string()),
            color,
            sort_order,
            is_active: true,
        })
        .await?;
        category_ids.push(cat.id);
    }

    let national_id = category_ids[0];
    let politics_id = category_ids[1];
    let economy_id = category_ids[2];
    let world_id = category_ids[3];
    let sports_id = category_ids[4];
    let tech_id = category_ids[5];
    let entertainment_id = category_ids[6];
    let opinion_id = category_ids[7];

    let rss_source = create!(NewsSource {
        name: "বিএসএস জাতীয় বার্তা ফিড",
        feed_url: "https://www.bssnews.net/rss.xml",
        source_type: SourceType::Rss,
        default_category_id: Some(national_id),
        automation_mode: AutomationMode::ReviewRequired,
        is_active: true,
    })
    .await?;

    let _tech_source = create!(NewsSource {
        name: "গ্লোবাল টেক ও এআই ফিড",
        feed_url: "https://techcrunch.com/feed/",
        source_type: SourceType::Rss,
        default_category_id: Some(tech_id),
        automation_mode: AutomationMode::ReviewRequired,
        is_active: true,
    })
    .await?;

    let _sports_source = create!(NewsSource {
        name: "আন্তর্জাতিক ক্রিকেট আপডেট",
        feed_url: "https://www.espncricinfo.com/rss/content/story/feeds/0.xml",
        source_type: SourceType::Rss,
        default_category_id: Some(sports_id),
        automation_mode: AutomationMode::AutoPublish,
        is_active: true,
    })
    .await?;

    let _bbc_source = create!(NewsSource {
        name: "BBC Bangla",
        feed_url: "https://news-api-v2.vercel.app/api/news",
        source_type: SourceType::Api,
        default_category_id: Some(national_id),
        automation_mode: AutomationMode::ReviewRequired,
        is_active: true,
    })
    .await?;

    let now = laravel::now();

    let articles = [
        (
            national_id,
            "ডিজিটাল নাগরিক সেবায় একীভূত প্ল্যাটফর্ম চালু হচ্ছে আগামী মাসে",
            Some("জাতীয় ডিজিটাল রূপান্তর"),
            "digital-nagorik-platform-launch",
            "দেশের সব সরকারি ও পৌর সেবাকে একটি একক ওয়েব ও মোবাইল গেটওয়ের আওতায় আনতে নতুন সমন্বিত প্ল্যাটফর্ম চালু হতে যাচ্ছে।",
            r#"["জন্ম নিবন্ধন, পাসপোর্ট ও ভূমি সেবা একই আইডিতে যুক্ত হবে","মোবাইল অ্যাপ ও ওয়েব পোর্টালে ২৪ ঘণ্টা সেবা মিলবে","জেলা পর্যায়ে হেল্পডেস্ক ও রিয়েল-টাইম ট্র্যাকিং চালু থাকবে"]"#,
            "সাধারণ মানুষের দোরগোড়ায় দ্রুত ও স্বচ্ছ সরকারি সেবা পৌঁছে দিতে আগামী মাস থেকে পরীক্ষামূলকভাবে চালু হচ্ছে একীভূত ডিজিটাল নাগরিক সেবা প্ল্যাটফর্ম।\n\nসংশ্লিষ্ট মন্ত্রণালয়ের কর্মকর্তারা জানিয়েছেন, এতদিন আলাদা আলাদা ওয়েবসাইট ও দপ্তরে ঘুরতে হতো নাগরিকদের। নতুন ব্যবস্থায় একটি একক ভেরিফায়েড প্রোফাইল ব্যবহার করেই নাগরিকেরা আবেদন, ফি পরিশোধ ও সনদ সংগ্রহ করতে পারবেন।\n\nপ্রযুক্তি বিশেষজ্ঞরা বলছেন, ডেটা সুরক্ষা ও সার্ভার সক্ষমতা নিশ্চিত করা গেলে এই উদ্যোগ প্রশাসনিক দীর্ঘসূত্রতা উল্লেখযোগ্যভাবে কমিয়ে আনবে।",
            Some("https://images.unsplash.com/photo-1517245386807-bb43f82c33c4?auto=format&fit=crop&w=1200&q=80"),
            Some("রাজধানীতে নতুন ডিজিটাল সেবা কেন্দ্রের উদ্বোধনী প্রস্তুতি। ছবি: কালোচোখ"),
            "কালোচোখ প্রতিবেদক",
            ArticleStatus::Published,
            true,
            true,
            false,
            1840,
            Some(now.clone() - 18.minutes()),
        ),
        (
            economy_id,
            "রপ্তানি আয়ে নতুন গতি: তৈরি পোশাকের পাশাপাশি বাড়ছে আইটি ও চামড়াজাত পণ্য",
            Some("অর্থনীতির হালচাল"),
            "export-growth-it-leather-sector",
            "চলতি অর্থবছরের প্রথম প্রান্তিকে বহুমুখী রপ্তানি খাতে ইতিবাচক প্রবৃদ্ধি দেখা গেছে, বিশেষ করে সফটওয়্যার ও চামড়াজাত পণ্যে।",
            r#"["রপ্তানি আয়ে ১২ শতাংশের বেশি প্রবৃদ্ধি","ইউরোপ ও উত্তর আমেরিকার বাজারে নতুন ক্রয়াদেশ","উদ্যোক্তাদের জন্য স্বল্পসুদে রপ্তানি তহবিলের দাবি"]"#,
            "দেশের রপ্তানি ঝুড়ি বৈচিত্র্যময় করার দীর্ঘদিনের প্রচেষ্টায় আশাব্যঞ্জক সাড়া মিলছে। রপ্তানি উন্নয়ন পরিসংখ্যান অনুযায়ী, প্রচলিত তৈরি পোশাক খাতের পাশাপাশি তথ্যপ্রযুক্তি সেবা, প্রক্রিয়াজাত খাদ্য ও চামড়াজাত পণ্যের চালান উল্লেখযোগ্য হারে বেড়েছে।\n\nঅর্থনীতিবিদদের মতে, বন্দর ব্যবস্থাপনা আরও দ্রুত করা এবং জ্বালানি সরবরাহ স্থিতিশীল রাখা গেলে আগামী বছর রপ্তানি আয় নতুন মাইলফলক স্পর্শ করবে।",
            Some("https://images.unsplash.com/photo-1586528116311-ad8dd3c8310d?auto=format&fit=crop&w=1200&q=80"),
            Some("চট্টগ্রাম বন্দরে রপ্তানিমুখী কনটেইনার হ্যান্ডলিং। ছবি: সংগৃহীত"),
            "অর্থনীতি ডেস্ক",
            ArticleStatus::Published,
            false,
            true,
            false,
            1120,
            Some(now.clone() - 55.minutes()),
        ),
        (
            sports_id,
            "মিরপুরে শেষ ওভারের নাটকীয়তায় রুদ্ধশ্বাস জয় পেল বাংলাদেশ",
            Some("ক্রিকেট"),
            "mirpur-last-over-thriller-win",
            "শ্বাসরুদ্ধকর শেষ ওভারে দুর্দান্ত বোলিংয়ে ৪ রানের জয় তুলে নিয়ে সিরিজে সমতা ফেরাল টাইগাররা।",
            r#"["শেষ ৬ বলে প্রয়োজন ছিল ১১ রান","শরিফুলের নিখুঁত ইয়র্কারে ভেঙে যায় প্রতিপক্ষের আশা","ম্যাচসেরা হয়েছেন তাওহীদ হৃদয়"]"#,
            "মিরপুর শের-ই-বাংলা জাতীয় ক্রিকেট স্টেডিয়ামে হাজারো দর্শকের উল্লাসে ভাসল গ্যালারি। শেষ ওভারে জয়ের জন্য প্রতিপক্ষের দরকার ছিল ১১ রান, হাতে ছিল ৩ উইকেট।\n\nচাপের মুহূর্তে দারুণ নিয়ন্ত্রিত বোলিং করে মাত্র ৬ রান দিয়ে ১ উইকেট তুলে নেন বাঁহাতি পেসার। এর আগে মাঝের ওভারে তাওহীদ হৃদয়ের ঝড়ো অর্ধশতক দলকে লড়াকু পুঁজি এনে দেয়।",
            Some("https://images.unsplash.com/photo-1531415074968-036ba1b575da?auto=format&fit=crop&w=1200&q=80"),
            Some("জয়ের পর মাঠে বাংলাদেশ দলের উদযাপন। ছবি: কালোচোখ"),
            "ক্রীড়া প্রতিবেদক",
            ArticleStatus::Published,
            true,
            false,
            false,
            2450,
            Some(now.clone() - 2.hours()),
        ),
        (
            tech_id,
            "বাংলা ভাষায় এআই গবেষণা ও ভয়েস অ্যাসিস্ট্যান্ট তৈরিতে তরুণদের নতুন উদ্যোগ",
            Some("কৃত্রিম বুদ্ধিমত্তা"),
            "bangla-ai-voice-assistant-initiative",
            "আঞ্চলিক উচ্চারণ বুঝতে সক্ষম এমন উন্মুক্ত বাংলা ভয়েস মডেল তৈরি করছেন ঢাকার একদল প্রকৌশলী।",
            r#"["৬৪ জেলার আঞ্চলিক টান শনাক্ত করতে সক্ষম মডেল","কৃষি ও স্বাস্থ্য পরামর্শে বাংলা ভয়েস বট","গিটহাবে ওপেন-সোর্স ডেটাসেট প্রকাশের পরিকল্পনা"]"#,
            "বাংলা ভাষায় প্রযুক্তি ব্যবহার সহজ করতে নতুন প্রজন্মের ডেভেলপাররা তৈরি করছেন সম্পূর্ণ দেশীয় ভয়েস রিকগনিশন ও সারসংক্ষেপ মডেল।\n\nপ্রকল্পটির প্রধান গবেষক জানান, প্রমিত বাংলার পাশাপাশি আঞ্চলিক উচ্চারণ সঠিকভাবে বুঝতে না পারায় সাধারণ মানুষ ভয়েস প্রযুক্তির সুবিধা নিতে পারেন না। নতুন ডেটাসেট সেই ব্যবধান ঘুচিয়ে দেবে।",
            Some("https://images.unsplash.com/photo-1677442136019-21780ecad995?auto=format&fit=crop&w=1200&q=80"),
            Some("ঢাকার একটি টেক ল্যাবে বাংলা এআই মডেল প্রশিক্ষণের কাজ চলছে"),
            "প্রযুক্তি ডেস্ক",
            ArticleStatus::Published,
            false,
            false,
            false,
            980,
            Some(now.clone() - 4.hours()),
        ),
        (
            world_id,
            "জলবায়ু অর্থায়ন ও নবায়নযোগ্য জ্বালানি নিয়ে বৈশ্বিক সম্মেলনে নতুন সমঝোতা",
            Some("আন্তর্জাতিক"),
            "climate-finance-renewable-summit-deal",
            "উন্নয়নশীল দেশগুলোর সবুজ জ্বালানি রূপান্তরে স্বল্পসুদে তহবিল বাড়াতে একমত হয়েছে অংশগ্রহণকারী রাষ্ট্রগুলো।",
            r#"["জলবায়ু ঝুঁকিপূর্ণ দেশের জন্য অগ্রাধিকার বরাদ্দ","সৌর ও বায়ু বিদ্যুতে প্রযুক্তি হস্তান্তর চুক্তি","প্রতি বছর অগ্রগতি পর্যালোচনার কাঠামো"]"#,
            "বিশ্বজুড়ে জলবায়ু পরিবর্তনের অভিঘাত মোকাবিলায় নতুন অর্থায়ন কাঠামো নিয়ে সপ্তাহব্যাপী আলোচনার পর যৌথ ঘোষণা এসেছে।\n\nচুক্তির আওতায় উপকূলীয় ও ঝুঁকিপূর্ণ দেশগুলোতে টেকসই অবকাঠামো ও সৌরবিদ্যুৎ প্রকল্পে দ্রুত অর্থ ছাড়ের প্রতিশ্রুতি দেওয়া হয়েছে।",
            Some("https://images.unsplash.com/photo-1473341304170-971dccb5ac1e?auto=format&fit=crop&w=1200&q=80"),
            Some("নবায়নযোগ্য জ্বালানি অবকাঠামো। ছবি: রয়টার্স/প্রতীকী"),
            "আন্তর্জাতিক ডেস্ক",
            ArticleStatus::Published,
            false,
            false,
            false,
            615,
            Some(now.clone() - 6.hours()),
        ),
        (
            politics_id,
            "স্থানীয় সরকার শক্তিশালীকরণ ও স্বচ্ছতা নিশ্চিতে সংস্কার প্রস্তাব পেশ",
            Some("নীতি ও সংস্কার"),
            "local-government-reform-proposal",
            "সিটি করপোরেশন ও ইউনিয়ন পরিষদের আর্থিক জবাবদিহি বাড়াতে নতুন খসড়া সুপারিশমালা প্রকাশ করা হয়েছে।",
            r#"["উন্মুক্ত বাজেট ও ডিজিটাল অডিট ব্যবস্থা","নাগরিক শুনানির মাধ্যমে প্রকল্প অনুমোদন","স্থানীয় পর্যায়ে দ্রুত সেবা নিষ্পত্তির সময়সীমা"]"#,
            "স্থানীয় শাসন ব্যবস্থাকে আরও কার্যকর ও জনবান্ধব করতে বিশেষজ্ঞ প্যানেল একটি বিস্তৃত সংস্কার প্রস্তাব জমা দিয়েছে।\n\nপ্রস্তাবে বলা হয়েছে, প্রতিটি উন্নয়ন প্রকল্পের ব্যয় ও অগ্রগতি অনলাইনে সবার জন্য উন্মুক্ত থাকলে দুর্নীতি কমবে এবং জনগণের আস্থা বাড়বে।",
            Some("https://images.unsplash.com/photo-1529107386315-e1a2ed48a620?auto=format&fit=crop&w=1200&q=80"),
            None,
            "রাজনৈতিক প্রতিবেদক",
            ArticleStatus::Published,
            false,
            false,
            false,
            730,
            Some(now.clone() - 9.hours()),
        ),
        (
            entertainment_id,
            "শীতকালীন বই ও চলচ্চিত্র উৎসবে তরুণ নির্মাতাদের জয়জয়কার",
            Some("সংস্কৃতি"),
            "winter-film-book-festival-highlights",
            "স্বাধীন ধারার স্বল্পদৈর্ঘ্য চলচ্চিত্র ও নতুন প্রজন্মের লেখকদের বই ঘিরে দর্শক-পাঠকদের ব্যাপক ভিড় জমেছে।",
            r#"["তিন দিনে প্রদর্শিত হয়েছে ২৪টি স্বাধীন চলচ্চিত্র","তরুণ লেখকদের অনুবাদ ও প্রবন্ধ বইয়ে বিশেষ আগ্রহ","আগামী সপ্তাহান্তে ঘোষণা হবে দর্শক জরিপ পুরস্কার"]"#,
            "রাজধানীর শিল্পকলা প্রাঙ্গণে চলছে সপ্তাহব্যাপী শীতকালীন সাহিত্য ও চলচ্চিত্র উৎসব। প্রতিদিন বিকেল থেকেই তরুণ দর্শক ও পাঠকদের উপস্থিতিতে মুখর হয়ে উঠছে উৎসব চত্বর।\n\nআয়োজকেরা জানান, মৌলিক গল্প ও প্রামাণ্যচিত্র নির্মাণে তরুণদের অংশগ্রহণ এবার আগের সব রেকর্ড ছাড়িয়েছে।",
            Some("https://images.unsplash.com/photo-1489599849927-2ee91cede3ba?auto=format&fit=crop&w=1200&q=80"),
            None,
            "বিনোদন ডেস্ক",
            ArticleStatus::Published,
            false,
            false,
            false,
            490,
            Some(now.clone() - 12.hours()),
        ),
        (
            opinion_id,
            "তথ্যপ্রবাহের যুগে যাচাইকৃত সাংবাদিকতা কেন আগের চেয়ে বেশি জরুরি",
            Some("সম্পাদকীয় কলাম"),
            "verified-journalism-in-automation-era",
            "গতি ও অটোমেশনের পাশাপাশি তথ্যের সত্যতা যাচাই-ই আধুনিক সংবাদমাধ্যমের প্রকৃত শক্তি।",
            r#"["ভুয়া তথ্য দ্রুত ছড়িয়ে পড়ার ঝুঁকি বাড়ছে","প্রযুক্তি হতে হবে সম্পাদকের সহায়ক, বিকল্প নয়","পাঠকের বিশ্বাসই সংবাদমাধ্যমের সবচেয়ে বড় পুঁজি"]"#,
            "সামাজিক যোগাযোগমাধ্যমের এই সময়ে কোনো খবর ঘটামাত্র কয়েক সেকেন্ডের মধ্যে তা লাখো মানুষের হাতে পৌঁছে যায়। কিন্তু গতির এই প্রতিযোগিতায় সবচেয়ে বড় চ্যালেঞ্জ হলো তথ্যের নির্ভরযোগ্যতা বজায় রাখা।\n\nকালোচোখ বিশ্বাস করে, আধুনিক অটোমেশন আমাদের কাজের গতি বাড়াবে, কিন্তু প্রতিটি সংবাদের চূড়ান্ত যাচাই ও নৈতিক দায়িত্ব থাকবে মানব সম্পাদকের হাতেই—সত্যের পাশে, সবসময়।",
            Some("https://images.unsplash.com/photo-1504711434969-e33886168f5c?auto=format&fit=crop&w=1200&q=80"),
            None,
            "সম্পাদকীয় ডেস্ক",
            ArticleStatus::Published,
            false,
            false,
            false,
            820,
            Some(now - 16.hours()),
        ),
        (
            national_id,
            "[এআই খসড়া] মেট্রোরেল স্টেশনে নতুন ই-টিকিটিং ও ডিজিটাল পাস সুবিধা চালুর প্রস্তুতি",
            Some("অটোমেশন রিভিউ কিউ"),
            "ai-draft-metrorail-eticketing",
            "যাত্রীদের দীর্ঘ লাইন কমাতে মোবাইল কিউআর কোড ও এনএফসি কার্ড রিচার্জ সুবিধা যুক্ত করার প্রাথমিক খসড়া।",
            r#"["মোবাইল ব্যাংকিংয়ের মাধ্যমে তাৎক্ষণিক পাস রিচার্জ","পিক আওয়ারে টিকিট কাউন্টারের ভিড় ৩০% কমার আশা","সম্পাদকের চূড়ান্ত অনুমোদনের অপেক্ষায়"]"#,
            "স্বয়ংক্রিয় ফিড থেকে সংগৃহীত তথ্যের ভিত্তিতে তৈরি খসড়া প্রতিবেদন। মেট্রোরেলের যাত্রীসেবা আরও সহজ করতে নতুন ডিজিটাল পাস ও মোবাইল টিকিটিং সিস্টেম চালুর পরিকল্পনা চলছে।\n\nপ্রকাশের আগে অনুগ্রহ করে মূল তথ্য যাচাই ও শিরোনাম সম্পাদনা করুন।",
            Some("https://images.unsplash.com/photo-1544620347-c4fd4a3d5957?auto=format&fit=crop&w=1200&q=80"),
            None,
            "বিএসএস জাতীয় বার্তা ফিড",
            ArticleStatus::PendingReview,
            false,
            false,
            true,
            0,
            None,
        ),
        (
            tech_id,
            "[এআই খসড়া] ওয়েব ও টেলিগ্রামে তাৎক্ষণিক সাইবার নিরাপত্তা সতর্কতা চালু",
            Some("অটোমেশন রিভিউ কিউ"),
            "ai-draft-cyber-alert-bulletin",
            "ফিশিং লিংক ও ভুয়া ব্যাংকিং অ্যাপ থেকে ব্যবহারকারীদের সুরক্ষিত রাখতে সাপ্তাহিক নিরাপত্তা বুলেটিন।",
            r#"["অচেনা এপিকে ফাইল ইনস্টল না করার পরামর্শ","টু-ফ্যাক্টর অথেনটিকেশন সক্রিয় রাখার আহ্বান"]"#,
            "প্রযুক্তি ফিড থেকে সংগৃহীত খসড়া। সম্প্রতি মোবাইল ব্যবহারকারীদের লক্ষ্য করে ভুয়া পুরস্কার ও ব্যাংক আপডেটের নামে ফিশিং বার্তা ছড়ানো হচ্ছে।\n\nসম্পাদক অনুমোদন করলে এটি ওয়েবসাইট ও টেলিগ্রামে একসাথে প্রকাশিত হবে।",
            None,
            None,
            "গ্লোবাল টেক ও এআই ফিড",
            ArticleStatus::PendingReview,
            false,
            false,
            true,
            0,
            None,
        ),
    ];

    for (
        category_id,
        title,
        subtitle,
        slug,
        summary,
        tldr_points,
        body,
        cover_image_url,
        cover_caption,
        source_name,
        status,
        is_breaking,
        is_featured,
        is_ai_assisted,
        views_count,
        published_at,
    ) in articles
    {
        let source_id = if is_ai_assisted { Some(rss_source.id) } else { None };

        create!(Article {
            category_id,
            author_id: Some(admin.id),
            source_id,
            title,
            subtitle: subtitle.map(str::to_string),
            slug,
            summary,
            tldr_points: Some(tldr_points.to_string()),
            body,
            cover_image_url: cover_image_url.map(str::to_string),
            cover_caption: cover_caption.map(str::to_string),
            source_name: Some(source_name.to_string()),
            status,
            is_breaking,
            is_featured,
            is_ai_assisted,
            publish_web: true,
            publish_telegram: true,
            publish_facebook: is_featured || is_breaking,
            publish_instagram: is_featured,
            publish_x: is_breaking,
            views_count,
            published_at,
        })
        .await?;
    }

    Ok(())
}
