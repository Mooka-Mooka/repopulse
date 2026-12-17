//! تعدد اللغات: العربية والإنجليزية والصينية المبسطة والكورية.
//! العربية RTL، والبقية LTR. الافتراضي: `?lang=` ثم الكوكي ثم Accept-Language ثم العربية.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Ar,
    En,
    Zh,
    Ko,
}

impl Lang {
    pub const ALL: [Lang; 4] = [Lang::En, Lang::Ar, Lang::Zh, Lang::Ko];

    pub fn code(&self) -> &'static str {
        match self {
            Lang::Ar => "ar",
            Lang::En => "en",
            Lang::Zh => "zh",
            Lang::Ko => "ko",
        }
    }

    pub fn html_lang(&self) -> &'static str {
        match self {
            Lang::Ar => "ar",
            Lang::En => "en",
            Lang::Zh => "zh-CN",
            Lang::Ko => "ko",
        }
    }

    pub fn dir(&self) -> &'static str {
        match self {
            Lang::Ar => "rtl",
            _ => "ltr",
        }
    }

    pub fn native_name(&self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Ar => "العربية",
            Lang::Zh => "简体中文",
            Lang::Ko => "한국어",
        }
    }

    pub fn parse(s: &str) -> Option<Lang> {
        let s = s.trim().to_lowercase();
        let primary = s.split(['-', '_']).next().unwrap_or("");
        match primary {
            "ar" => Some(Lang::Ar),
            "en" => Some(Lang::En),
            "zh" => Some(Lang::Zh),
            "ko" => Some(Lang::Ko),
            _ => None,
        }
    }

    /// اختيار اللغة من ترويسة Accept-Language (أول لغة مدعومة بترتيب التفضيل).
    pub fn from_accept_language(header: &str) -> Option<Lang> {
        let mut parts: Vec<(&str, f64)> = header
            .split(',')
            .map(|p| {
                let mut it = p.split(';');
                let tag = it.next().unwrap_or("").trim();
                let q = it
                    .find_map(|kv| kv.trim().strip_prefix("q="))
                    .and_then(|v| v.parse::<f64>().ok())
                    .unwrap_or(1.0);
                (tag, q)
            })
            .collect();
        parts.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        parts.iter().find_map(|(tag, _)| Lang::parse(tag))
    }

    pub fn texts(&self) -> &'static Texts {
        match self {
            Lang::Ar => &AR,
            Lang::En => &EN,
            Lang::Zh => &ZH,
            Lang::Ko => &KO,
        }
    }
}

/// كل نصوص الواجهة والدرجات بلغة واحدة. القوالب ذات `{}` تُملأ في دوال التنسيق بالأسفل.
pub struct Texts {
    // الترويسة والتذييل والبيانات الوصفية
    pub site_name: &'static str,
    pub meta_description: &'static str,
    pub chip: &'static str,
    // الصفحة الرئيسية
    pub home_title: &'static str,
    pub hero_before: &'static str,
    pub hero_accent: &'static str,
    pub hero_after: &'static str,
    pub hero_sub: &'static str,
    pub search_label: &'static str,
    pub analyze_btn: &'static str,
    pub analyzing_btn: &'static str,
    pub try_examples: &'static str,
    pub how1_title: &'static str,
    pub how1_body: &'static str,
    pub how2_title: &'static str,
    pub how2_body: &'static str,
    pub how3_title: &'static str,
    pub how3_body: &'static str,
    pub recent_title: &'static str,
    pub enter_repo_error: &'static str,
    // بطاقة النتيجة
    pub back: &'static str,
    pub cached_note: &'static str,
    pub card_chip: &'static str,
    pub gauge_of: &'static str,
    pub no_license: &'static str,
    pub no_description: &'static str,
    pub stars_word: &'static str,
    pub forks_word: &'static str,
    pub language_label: &'static str,
    pub license_label: &'static str,
    pub copy_share: &'static str,
    pub copied: &'static str,
    pub share_x: &'static str,
    pub source_github: &'static str,
    pub strengths_title: &'static str,
    pub risks_title: &'static str,
    pub method_note: &'static str,
    // عناوين الدرجات الفرعية
    pub sub_activity: &'static str,
    pub sub_community: &'static str,
    pub sub_maintenance: &'static str,
    pub sub_bus: &'static str,
    pub sub_releases: &'static str,
    pub sub_docs: &'static str,
    // قوالب منسّقة
    pub weight_tpl: &'static str,          // {weight}
    pub result_title_tpl: &'static str,    // {repo}
    pub gauge_aria_tpl: &'static str,      // {score}
    // تفاصيل الدرجات
    pub activity_archived: &'static str,
    pub activity_today: &'static str,
    pub activity_yesterday: &'static str,
    pub activity_days_ago_tpl: &'static str, // {days}
    pub activity_last_push_tpl: &'static str, // {when}
    pub activity_no_date: &'static str,
    pub community_tpl: &'static str,       // {stars} {forks} {watchers}
    pub maintenance_archived: &'static str,
    pub maintenance_tpl: &'static str,     // {issues} {stars}
    pub bus_no_data: &'static str,
    pub bus_contributor_fallback: &'static str,
    pub bus_tpl: &'static str,             // {name} {share} {count}
    pub releases_none: &'static str,
    pub releases_no_tag: &'static str,
    pub releases_tpl: &'static str,        // {count} {tag}
    pub docs_license_tpl: &'static str,    // {license}
    pub docs_license_mentioned: &'static str,
    pub docs_no_license: &'static str,
    pub docs_clear_description: &'static str,
    pub docs_topics_tpl: &'static str,     // {count}
    pub docs_homepage: &'static str,
    pub docs_joiner: &'static str,
    pub docs_period: &'static str,
    // نقاط القوة والمخاطر
    pub strength_activity: &'static str,
    pub strength_community_tpl: &'static str, // {stars}
    pub strength_bus: &'static str,
    pub strength_releases: &'static str,
    pub strength_docs: &'static str,
    pub strength_maintenance: &'static str,
    pub risk_archived: &'static str,
    pub risk_stale: &'static str,
    pub risk_bus_tpl: &'static str,        // {share}
    pub risk_maintenance_tpl: &'static str, // {issues}
    pub risk_no_license: &'static str,
    pub risk_releases: &'static str,
    pub risk_community: &'static str,
    pub no_strengths: &'static str,
    pub no_risks: &'static str,
    // نص المشاركة
    pub share_tpl: &'static str,           // {repo} {score} {verdict} {stars} {language_part}
    pub share_language_tpl: &'static str,  // {language}
    // أخطاء تحليل المدخل
    pub parse_empty: &'static str,
    pub parse_bad_format: &'static str,
    pub parse_bad_chars: &'static str,
    // أخطاء GitHub
    pub err_not_found_tpl: &'static str,   // {repo}
    pub err_rate_limited: &'static str,
    pub err_upstream_tpl: &'static str,    // {detail}
    pub err_forbidden: &'static str,
    pub err_status_tpl: &'static str,      // {status}
    pub err_bad_response_tpl: &'static str, // {detail}
    pub err_api_repo_required: &'static str,
}

/// استبدال بسيط لعناصر `{key}` في القوالب.
pub fn fill(tpl: &str, pairs: &[(&str, &str)]) -> String {
    let mut out = tpl.to_string();
    for (k, v) in pairs {
        out = out.replace(&format!("{{{k}}}"), v);
    }
    out
}

pub static AR: Texts = Texts {
    site_name: "RepoPulse بالعربي",
    meta_description: "حلّل نبض أي مشروع مفتوح المصدر على GitHub: نشاطه ومجتمعه وصيانته وعامل الحافلة، بشرح عربي وبطاقة MOOKA.",
    chip: "برمجية مفتوحة المصدر · نبض المشروع",
    home_title: "قياس نبض المشاريع مفتوحة المصدر",
    hero_before: "هل مشروعك المفتوح ",
    hero_accent: "نابض",
    hero_after: "… أم يحتضر؟",
    hero_sub: "الصق رابط أي مستودع على GitHub، فيقيس RepoPulse نشاطه ومجتمعه وصيانته وعامل الحافلة وإصداراته وتوثيقه، ويعطيك درجة نبض من 100 وحكمًا عربيًا صريحًا قبل أن تعتمد عليه.",
    search_label: "رابط مستودع GitHub أو owner/repo",
    analyze_btn: "حلّل النبض",
    analyzing_btn: "جارٍ قياس النبض…",
    try_examples: "جرّب بنقرة:",
    how1_title: "النشاط والصيانة",
    how1_body: "متى دُفع الكود آخر مرة؟ وكم مشكلة مفتوحة تتراكم مقابل حجم المجتمع؟",
    how2_title: "المجتمع وعامل الحافلة",
    how2_body: "نجوم وفورك ومراقبون، وهل ينهار المشروع إذا توقف شخص واحد؟",
    how3_title: "الإصدارات والرخصة",
    how3_body: "انتظام الإصدارات وحداثتها، ووضوح الرخصة والتوثيق للاستخدام الآمن.",
    recent_title: "آخر التحليلات",
    enter_repo_error: "أدخل رابط مستودع GitHub أو بصيغة owner/repo.",
    back: "→ تحليل مشروع آخر",
    cached_note: "نتيجة محفوظة مؤقتًا (أقل من ساعة)",
    card_chip: "بطاقة نبض المشروع",
    gauge_of: "من 100",
    no_license: "بلا رخصة",
    no_description: "لا وصف للمشروع على GitHub.",
    stars_word: "نجمة",
    forks_word: "فورك",
    language_label: "اللغة",
    license_label: "الرخصة",
    copy_share: "نسخ نص المشاركة",
    copied: "تم النسخ ✓",
    share_x: "مشاركة على X",
    source_github: "المصدر على GitHub",
    strengths_title: "نقاط القوة",
    risks_title: "المخاطر",
    method_note: "الدرجة تقديرية من بيانات GitHub العامة (آخر دفع، نجوم، مشاكل مفتوحة، مساهمون، إصدارات، رخصة) بأوزان معلنة: النشاط 25%، المجتمع 20%، الصيانة 15%، عامل الحافلة 15%، الإصدارات 15%، التوثيق والرخصة 10%. ليست حكمًا نهائيًا على جودة الكود.",
    sub_activity: "النشاط",
    sub_community: "المجتمع",
    sub_maintenance: "الصيانة",
    sub_bus: "عامل الحافلة",
    sub_releases: "الإصدارات",
    sub_docs: "التوثيق والرخصة",
    weight_tpl: "الوزن في الدرجة: {weight}%",
    result_title_tpl: "نبض {repo}",
    gauge_aria_tpl: "درجة النبض {score} من 100",
    activity_archived: "المستودع مؤرشف رسميًا من مالكه؛ لا تطوير جديد متوقع.",
    activity_today: "اليوم",
    activity_yesterday: "أمس",
    activity_days_ago_tpl: "قبل {days} يوم",
    activity_last_push_tpl: "آخر دفع للكود (push) كان {when}.",
    activity_no_date: "لا يتوفر تاريخ آخر دفع من GitHub.",
    community_tpl: "{stars} نجمة، {forks} فورك، {watchers} مراقب.",
    maintenance_archived: "مؤرشف: لا معالجة للمشاكل المفتوحة.",
    maintenance_tpl: "{issues} مشكلة/طلب سحب مفتوح مقابل حجم مجتمع {stars} نجمة.",
    bus_no_data: "لا تتوفر بيانات مساهمين كافية؛ درجة محايدة.",
    bus_contributor_fallback: "مساهم",
    bus_tpl: "أكبر مساهم ({name}) يملك {share}% من المساهمات ضمن أول {count} مساهم.",
    releases_none: "لا إصدارات منشورة على GitHub Releases.",
    releases_no_tag: "بلا وسم",
    releases_tpl: "{count} إصدار ضمن آخر عيّنة، والأحدث {tag}.",
    docs_license_tpl: "رخصة {license}",
    docs_license_mentioned: "مذكورة",
    docs_no_license: "لا رخصة معلنة",
    docs_clear_description: "وصف واضح",
    docs_topics_tpl: "{count} موضوع تصنيفي",
    docs_homepage: "موقع/توثيق خارجي",
    docs_joiner: "، ",
    docs_period: ".",
    strength_activity: "الكود يُدفع بانتظام؛ المشروع تحت تطوير فعلي الآن.",
    strength_community_tpl: "مجتمع كبير ({stars} نجمة) يعني مستخدمين ومساهمين محتملين وحلولًا جاهزة لمشاكلك.",
    strength_bus: "المساهمات موزعة على عدة أشخاص؛ لا يعتمد المشروع على فرد واحد.",
    strength_releases: "إصدارات منتظمة وحديثة؛ يمكنك تتبّع التغييرات بثقة.",
    strength_docs: "رخصة وتوثيق واضحان يسهّلان الاستخدام القانوني والبدء السريع.",
    strength_maintenance: "عدد المشاكل المفتوحة منخفض مقارنة بحجم المجتمع.",
    risk_archived: "المستودع مؤرشف رسميًا: لن تصله إصلاحات أمنية أو مزايا جديدة.",
    risk_stale: "لم يُدفع كود جديد منذ مدة طويلة؛ قد يكون المشروع مهجورًا.",
    risk_bus_tpl: "عامل حافلة مرتفع: مساهم واحد يملك {share}% من المساهمات؛ توقّفه قد يوقف المشروع.",
    risk_maintenance_tpl: "تراكم {issues} مشكلة مفتوحة يشير إلى صيانة متعثرة أو طلب يفوق قدرة الفريق.",
    risk_no_license: "لا رخصة معلنة: قانونيًا لا يحق لك استخدام الكود أو توزيعه دون إذن صريح.",
    risk_releases: "إصدارات قليلة أو قديمة؛ تثبيت نسخة مستقرة والترقية بأمان أصعب.",
    risk_community: "مجتمع صغير: دعم أقل، واحتمال توقف المشروع أعلى.",
    no_strengths: "لا نقاط قوة بارزة في البيانات العامة الحالية.",
    no_risks: "لا مخاطر بارزة في البيانات العامة الحالية.",
    share_tpl: "نبض مشروع {repo} على RepoPulse: {score}/100 — {verdict} 💓\n{stars} نجمة على GitHub{language_part}\nحلّله بنفسك قبل أن تعتمد عليه.\n#مفتوح_المصدر #OpenSource",
    share_language_tpl: "، بلغة {language}",
    parse_empty: "أدخل رابط مستودع GitHub أو بصيغة owner/repo.",
    parse_bad_format: "صيغة غير صالحة. مثال صحيح: gofiber/fiber أو https://github.com/gofiber/fiber",
    parse_bad_chars: "اسم المالك أو المستودع يحتوي أحرفًا غير صالحة.",
    err_not_found_tpl: "المستودع «{repo}» غير موجود على GitHub، أو أنه خاص. تحقق من الاسم وحاول مجددًا.",
    err_rate_limited: "بلغنا حدّ طلبات GitHub API المؤقت. انتظر قليلًا ثم حاول مجددًا، أو عيّن GITHUB_TOKEN لرفع الحد.",
    err_upstream_tpl: "تعذّر الاتصال بـGitHub حاليًا: {detail}",
    err_forbidden: "رفض GitHub الطلب (403).",
    err_status_tpl: "ردّ GitHub بحالة {status}",
    err_bad_response_tpl: "ردّ غير مفهوم من GitHub: {detail}",
    err_api_repo_required: "معامل repo مطلوب، مثال: /api/analyze?repo=gofiber/fiber",
};

pub static EN: Texts = Texts {
    site_name: "RepoPulse",
    meta_description: "Measure the pulse of any open-source project on GitHub: activity, community, maintenance, and bus factor — with a clear verdict and a MOOKA result card.",
    chip: "Open Source · Project Pulse",
    home_title: "Open-source project pulse checker",
    hero_before: "Is your open-source project ",
    hero_accent: "pulsing",
    hero_after: "… or fading away?",
    hero_sub: "Paste any GitHub repository link and RepoPulse measures its activity, community, maintenance, bus factor, releases, and documentation — then gives you a pulse score out of 100 and a plain verdict before you depend on it.",
    search_label: "GitHub repository URL or owner/repo",
    analyze_btn: "Analyze pulse",
    analyzing_btn: "Measuring pulse…",
    try_examples: "Try with one click:",
    how1_title: "Activity & maintenance",
    how1_body: "When was code last pushed? How many open issues are piling up relative to the community size?",
    how2_title: "Community & bus factor",
    how2_body: "Stars, forks, and watchers — and would the project collapse if one person stopped?",
    how3_title: "Releases & license",
    how3_body: "How regular and recent releases are, and whether the license and docs make safe use clear.",
    recent_title: "Recent analyses",
    enter_repo_error: "Enter a GitHub repository URL or use the owner/repo format.",
    back: "← Analyze another project",
    cached_note: "Cached result (less than an hour old)",
    card_chip: "Project pulse card",
    gauge_of: "out of 100",
    no_license: "No license",
    no_description: "No project description on GitHub.",
    stars_word: "stars",
    forks_word: "forks",
    language_label: "Language",
    license_label: "License",
    copy_share: "Copy share text",
    copied: "Copied ✓",
    share_x: "Share on X",
    source_github: "Source on GitHub",
    strengths_title: "Strengths",
    risks_title: "Risks",
    method_note: "The score is an estimate from public GitHub data (last push, stars, open issues, contributors, releases, license) with published weights: Activity 25%, Community 20%, Maintenance 15%, Bus Factor 15%, Releases 15%, Documentation & License 10%. It is not a final judgment on code quality.",
    sub_activity: "Activity",
    sub_community: "Community",
    sub_maintenance: "Maintenance",
    sub_bus: "Bus Factor",
    sub_releases: "Releases",
    sub_docs: "Documentation & License",
    weight_tpl: "Weight in score: {weight}%",
    result_title_tpl: "Pulse of {repo}",
    gauge_aria_tpl: "Pulse score {score} out of 100",
    activity_archived: "The repository is officially archived by its owner; no new development is expected.",
    activity_today: "today",
    activity_yesterday: "yesterday",
    activity_days_ago_tpl: "{days} days ago",
    activity_last_push_tpl: "The last code push was {when}.",
    activity_no_date: "No last-push date is available from GitHub.",
    community_tpl: "{stars} stars, {forks} forks, {watchers} watchers.",
    maintenance_archived: "Archived: open issues are no longer handled.",
    maintenance_tpl: "{issues} open issues/pull requests against a community of {stars} stars.",
    bus_no_data: "Not enough contributor data available; neutral score.",
    bus_contributor_fallback: "a contributor",
    bus_tpl: "The top contributor ({name}) holds {share}% of contributions among the first {count} contributors.",
    releases_none: "No releases published on GitHub Releases.",
    releases_no_tag: "untagged",
    releases_tpl: "{count} releases in the latest sample, newest is {tag}.",
    docs_license_tpl: "{license} license",
    docs_license_mentioned: "mentioned",
    docs_no_license: "No declared license",
    docs_clear_description: "clear description",
    docs_topics_tpl: "{count} topics",
    docs_homepage: "external site/docs",
    docs_joiner: ", ",
    docs_period: ".",
    strength_activity: "Code is pushed regularly; the project is under active development right now.",
    strength_community_tpl: "A large community ({stars} stars) means users, potential contributors, and ready-made solutions to your problems.",
    strength_bus: "Contributions are spread across several people; the project does not depend on one individual.",
    strength_releases: "Regular, recent releases; you can track changes with confidence.",
    strength_docs: "A clear license and documentation make legal use and a quick start easy.",
    strength_maintenance: "Open issues are low relative to the community size.",
    risk_archived: "The repository is officially archived: it will receive no security fixes or new features.",
    risk_stale: "No new code has been pushed for a long time; the project may be abandoned.",
    risk_bus_tpl: "High bus-factor risk: one contributor holds {share}% of contributions; if they stop, the project may stop.",
    risk_maintenance_tpl: "A backlog of {issues} open issues suggests struggling maintenance or demand beyond the team's capacity.",
    risk_no_license: "No declared license: legally, you may not use or distribute the code without explicit permission.",
    risk_releases: "Few or old releases; pinning a stable version and upgrading safely is harder.",
    risk_community: "Small community: less support, and a higher chance the project stops.",
    no_strengths: "No notable strengths in the current public data.",
    no_risks: "No notable risks in the current public data.",
    share_tpl: "Pulse of {repo} on RepoPulse: {score}/100 — {verdict} 💓\n{stars} stars on GitHub{language_part}\nAnalyze it yourself before you depend on it.\n#OpenSource",
    share_language_tpl: ", written in {language}",
    parse_empty: "Enter a GitHub repository URL or use the owner/repo format.",
    parse_bad_format: "Invalid format. Valid example: gofiber/fiber or https://github.com/gofiber/fiber",
    parse_bad_chars: "The owner or repository name contains invalid characters.",
    err_not_found_tpl: "Repository “{repo}” was not found on GitHub, or it is private. Check the name and try again.",
    err_rate_limited: "We hit GitHub's temporary API rate limit. Wait a little and try again, or set GITHUB_TOKEN to raise the limit.",
    err_upstream_tpl: "Could not reach GitHub right now: {detail}",
    err_forbidden: "GitHub rejected the request (403).",
    err_status_tpl: "GitHub responded with status {status}",
    err_bad_response_tpl: "Unrecognized response from GitHub: {detail}",
    err_api_repo_required: "The repo parameter is required, e.g. /api/analyze?repo=gofiber/fiber",
};

pub static ZH: Texts = Texts {
    site_name: "RepoPulse",
    meta_description: "测量任何 GitHub 开源项目的脉搏：活跃度、社区、维护与巴士因子——给出明确结论和 MOOKA 结果卡片。",
    chip: "开源软件 · 项目脉搏",
    home_title: "开源项目脉搏检测",
    hero_before: "你的开源项目还在",
    hero_accent: "跳动",
    hero_after: "……还是正在消亡？",
    hero_sub: "粘贴任意 GitHub 仓库链接，RepoPulse 会测量它的活跃度、社区、维护、巴士因子、发版与文档，在你依赖它之前给出 100 分制的脉搏分数和直白结论。",
    search_label: "GitHub 仓库链接或 owner/repo",
    analyze_btn: "分析脉搏",
    analyzing_btn: "正在测量脉搏…",
    try_examples: "一键试用：",
    how1_title: "活跃度与维护",
    how1_body: "上次推送代码是什么时候？相对于社区规模，未关闭的 issue 堆积了多少？",
    how2_title: "社区与巴士因子",
    how2_body: "星标、fork 与 watcher——如果一个人停下，项目会崩溃吗？",
    how3_title: "发版与许可证",
    how3_body: "发版是否规律且近期，许可证与文档是否让安全使用一目了然。",
    recent_title: "最近分析",
    enter_repo_error: "请输入 GitHub 仓库链接，或使用 owner/repo 格式。",
    back: "← 分析另一个项目",
    cached_note: "缓存结果（一小时内）",
    card_chip: "项目脉搏卡片",
    gauge_of: "满分 100",
    no_license: "无许可证",
    no_description: "该项目在 GitHub 上没有描述。",
    stars_word: "星标",
    forks_word: "fork",
    language_label: "语言",
    license_label: "许可证",
    copy_share: "复制分享文本",
    copied: "已复制 ✓",
    share_x: "分享到 X",
    source_github: "GitHub 源码",
    strengths_title: "优势",
    risks_title: "风险",
    method_note: "该分数是基于 GitHub 公开数据（最近推送、星标、未关闭 issue、贡献者、发版、许可证）的估计，权重公开：活跃度 25%、社区 20%、维护 15%、巴士因子 15%、发版 15%、文档与许可证 10%。它不是对代码质量的最终判断。",
    sub_activity: "活跃度",
    sub_community: "社区",
    sub_maintenance: "维护",
    sub_bus: "巴士因子",
    sub_releases: "发版",
    sub_docs: "文档与许可证",
    weight_tpl: "占总分权重：{weight}%",
    result_title_tpl: "{repo} 的脉搏",
    gauge_aria_tpl: "脉搏分数 {score}，满分 100",
    activity_archived: "该仓库已被所有者正式归档；预计不会再有新开发。",
    activity_today: "今天",
    activity_yesterday: "昨天",
    activity_days_ago_tpl: "{days} 天前",
    activity_last_push_tpl: "上次推送代码是在{when}。",
    activity_no_date: "GitHub 未提供最近推送日期。",
    community_tpl: "{stars} 星标、{forks} fork、{watchers} watcher。",
    maintenance_archived: "已归档：未关闭的 issue 不再处理。",
    maintenance_tpl: "{issues} 个未关闭的 issue/PR，对应 {stars} 星标的社区规模。",
    bus_no_data: "贡献者数据不足；给予中性分数。",
    bus_contributor_fallback: "一位贡献者",
    bus_tpl: "头号贡献者（{name}）占前 {count} 位贡献者贡献的 {share}%。",
    releases_none: "未在 GitHub Releases 发布任何版本。",
    releases_no_tag: "无标签",
    releases_tpl: "最近样本中有 {count} 个版本，最新为 {tag}。",
    docs_license_tpl: "{license} 许可证",
    docs_license_mentioned: "已注明",
    docs_no_license: "未声明许可证",
    docs_clear_description: "描述清晰",
    docs_topics_tpl: "{count} 个 topics",
    docs_homepage: "外部网站/文档",
    docs_joiner: "、",
    docs_period: "。",
    strength_activity: "代码推送规律；项目目前正在积极开发中。",
    strength_community_tpl: "庞大的社区（{stars} 星标）意味着用户、潜在贡献者，以及现成的问题解决方案。",
    strength_bus: "贡献分布在多人之间；项目不依赖某一个人。",
    strength_releases: "发版规律且近期；你可以放心地跟踪变更。",
    strength_docs: "许可证与文档清晰，便于合法使用和快速上手。",
    strength_maintenance: "相对于社区规模，未关闭的 issue 较少。",
    risk_archived: "该仓库已被正式归档：不会再收到安全修复或新功能。",
    risk_stale: "很久没有推送新代码；项目可能已被放弃。",
    risk_bus_tpl: "巴士因子风险高：一位贡献者占贡献的 {share}%；他一停，项目可能就停。",
    risk_maintenance_tpl: "{issues} 个未关闭 issue 的积压表明维护吃力，或需求超出了团队能力。",
    risk_no_license: "未声明许可证：从法律上讲，未经明确许可你不能使用或分发该代码。",
    risk_releases: "版本少或过旧；锁定稳定版本并安全升级更困难。",
    risk_community: "社区较小：支持更少，项目停滞的可能性更高。",
    no_strengths: "当前公开数据中没有显著优势。",
    no_risks: "当前公开数据中没有显著风险。",
    share_tpl: "{repo} 在 RepoPulse 的脉搏：{score}/100 —— {verdict} 💓\nGitHub 上 {stars} 星标{language_part}\n在依赖它之前，先自己分析一下。\n#开源 #OpenSource",
    share_language_tpl: "，使用 {language} 编写",
    parse_empty: "请输入 GitHub 仓库链接，或使用 owner/repo 格式。",
    parse_bad_format: "格式无效。正确示例：gofiber/fiber 或 https://github.com/gofiber/fiber",
    parse_bad_chars: "所有者或仓库名称包含无效字符。",
    err_not_found_tpl: "在 GitHub 上找不到仓库“{repo}”，或它为私有。请检查名称后重试。",
    err_rate_limited: "已达到 GitHub API 的临时速率限制。请稍等片刻再重试，或设置 GITHUB_TOKEN 提高上限。",
    err_upstream_tpl: "目前无法连接 GitHub：{detail}",
    err_forbidden: "GitHub 拒绝了该请求（403）。",
    err_status_tpl: "GitHub 返回状态 {status}",
    err_bad_response_tpl: "无法识别 GitHub 的响应：{detail}",
    err_api_repo_required: "必须提供 repo 参数，例如：/api/analyze?repo=gofiber/fiber",
};

pub static KO: Texts = Texts {
    site_name: "RepoPulse",
    meta_description: "GitHub 오픈소스 프로젝트의 맥박을 측정하세요: 활동, 커뮤니티, 유지보수, 버스 팩터 — 명확한 결론과 MOOKA 결과 카드로.",
    chip: "오픈소스 · 프로젝트 맥박",
    home_title: "오픈소스 프로젝트 맥박 측정",
    hero_before: "당신의 오픈소스 프로젝트는 ",
    hero_accent: "뛰고",
    hero_after: " 있나요… 아니면 꺼져 가고 있나요?",
    hero_sub: "GitHub 저장소 링크를 붙여 넣으면 RepoPulse가 활동, 커뮤니티, 유지보수, 버스 팩터, 릴리스, 문서를 측정해 100점 만점 맥박 점수와 솔직한 결론을 의존하기 전에 알려 줍니다.",
    search_label: "GitHub 저장소 URL 또는 owner/repo",
    analyze_btn: "맥박 분석",
    analyzing_btn: "맥박 측정 중…",
    try_examples: "클릭 한 번으로 시험:",
    how1_title: "활동과 유지보수",
    how1_body: "마지막 코드 푸시는 언제였나요? 커뮤니티 규모에 비해 열린 이슈가 얼마나 쌓여 있나요?",
    how2_title: "커뮤니티와 버스 팩터",
    how2_body: "별, fork, watcher — 그리고 한 사람이 멈추면 프로젝트가 무너지나요?",
    how3_title: "릴리스와 라이선스",
    how3_body: "릴리스가 규칙적이고 최근인지, 라이선스와 문서가 안전한 사용을 명확히 하는지 봅니다.",
    recent_title: "최근 분석",
    enter_repo_error: "GitHub 저장소 URL을 입력하거나 owner/repo 형식을 사용하세요.",
    back: "← 다른 프로젝트 분석",
    cached_note: "캐시된 결과(1시간 이내)",
    card_chip: "프로젝트 맥박 카드",
    gauge_of: "100점 만점",
    no_license: "라이선스 없음",
    no_description: "GitHub에 프로젝트 설명이 없습니다.",
    stars_word: "별",
    forks_word: "fork",
    language_label: "언어",
    license_label: "라이선스",
    copy_share: "공유 문구 복사",
    copied: "복사됨 ✓",
    share_x: "X에 공유",
    source_github: "GitHub 소스",
    strengths_title: "강점",
    risks_title: "위험",
    method_note: "이 점수는 공개된 가중치(활동 25%, 커뮤니티 20%, 유지보수 15%, 버스 팩터 15%, 릴리스 15%, 문서와 라이선스 10%)로 GitHub 공개 데이터(마지막 푸시, 별, 열린 이슈, 기여자, 릴리스, 라이선스)에서 산출한 추정값입니다. 코드 품질에 대한 최종 판단이 아닙니다.",
    sub_activity: "활동",
    sub_community: "커뮤니티",
    sub_maintenance: "유지보수",
    sub_bus: "버스 팩터",
    sub_releases: "릴리스",
    sub_docs: "문서와 라이선스",
    weight_tpl: "점수 내 가중치: {weight}%",
    result_title_tpl: "{repo}의 맥박",
    gauge_aria_tpl: "맥박 점수 100점 만점에 {score}점",
    activity_archived: "저장소가 소유자에 의해 공식적으로 아카이브되었습니다. 새 개발은 기대하기 어렵습니다.",
    activity_today: "오늘",
    activity_yesterday: "어제",
    activity_days_ago_tpl: "{days}일 전",
    activity_last_push_tpl: "마지막 코드 푸시는 {when}이었습니다.",
    activity_no_date: "GitHub에서 마지막 푸시 날짜를 제공하지 않습니다.",
    community_tpl: "별 {stars}개, fork {forks}개, watcher {watchers}명.",
    maintenance_archived: "아카이브됨: 열린 이슈는 더 이상 처리되지 않습니다.",
    maintenance_tpl: "별 {stars}개 규모의 커뮤니티에 열린 이슈/PR {issues}개.",
    bus_no_data: "기여자 데이터가 충분하지 않아 중립 점수를 부여합니다.",
    bus_contributor_fallback: "기여자",
    bus_tpl: "최고 기여자({name})가 상위 {count}명 기여의 {share}%를 차지합니다.",
    releases_none: "GitHub Releases에 공개된 릴리스가 없습니다.",
    releases_no_tag: "태그 없음",
    releases_tpl: "최근 표본에 릴리스 {count}개, 최신은 {tag}입니다.",
    docs_license_tpl: "{license} 라이선스",
    docs_license_mentioned: "명시됨",
    docs_no_license: "선언된 라이선스 없음",
    docs_clear_description: "명확한 설명",
    docs_topics_tpl: "topics {count}개",
    docs_homepage: "외부 사이트/문서",
    docs_joiner: ", ",
    docs_period: ".",
    strength_activity: "코드가 규칙적으로 푸시됩니다. 프로젝트가 지금 활발히 개발 중입니다.",
    strength_community_tpl: "큰 커뮤니티(별 {stars}개)는 사용자, 잠재 기여자, 문제에 대한 기성 해결책을 의미합니다.",
    strength_bus: "기여가 여러 사람에게 분산되어 있어 프로젝트가 한 개인에게 의존하지 않습니다.",
    strength_releases: "규칙적이고 최근 릴리스가 있어 변경 사항을 안심하고 추적할 수 있습니다.",
    strength_docs: "명확한 라이선스와 문서 덕분에 합법적 사용과 빠른 시작이 쉽습니다.",
    strength_maintenance: "커뮤니티 규모에 비해 열린 이슈가 적습니다.",
    risk_archived: "저장소가 공식적으로 아카이브되었습니다. 보안 수정이나 새 기능을 받지 못합니다.",
    risk_stale: "오랫동안 새 코드가 푸시되지 않았습니다. 프로젝트가 버려졌을 수 있습니다.",
    risk_bus_tpl: "버스 팩터 위험이 높습니다: 기여자 한 명이 기여의 {share}%를 차지합니다. 그 사람이 멈추면 프로젝트도 멈출 수 있습니다.",
    risk_maintenance_tpl: "열린 이슈 {issues}개의 적체는 유지보수가 버겁거나 수요가 팀 역량을 넘었음을 시사합니다.",
    risk_no_license: "선언된 라이선스가 없습니다. 법적으로 명시적 허가 없이 코드를 사용하거나 배포할 수 없습니다.",
    risk_releases: "릴리스가 적거나 오래되었습니다. 안정 버전을 고정하고 안전하게 업그레이드하기 어렵습니다.",
    risk_community: "커뮤니티가 작습니다. 지원이 적고 프로젝트가 멈출 가능성이 높습니다.",
    no_strengths: "현재 공개 데이터에서 눈에 띄는 강점이 없습니다.",
    no_risks: "현재 공개 데이터에서 눈에 띄는 위험이 없습니다.",
    share_tpl: "RepoPulse에서 본 {repo}의 맥박: {score}/100 — {verdict} 💓\nGitHub 별 {stars}개{language_part}\n의존하기 전에 직접 분석해 보세요.\n#오픈소스 #OpenSource",
    share_language_tpl: ", {language}로 작성됨",
    parse_empty: "GitHub 저장소 URL을 입력하거나 owner/repo 형식을 사용하세요.",
    parse_bad_format: "잘못된 형식입니다. 올바른 예: gofiber/fiber 또는 https://github.com/gofiber/fiber",
    parse_bad_chars: "소유자 또는 저장소 이름에 잘못된 문자가 포함되어 있습니다.",
    err_not_found_tpl: "GitHub에서 저장소 “{repo}”를 찾을 수 없거나 비공개입니다. 이름을 확인하고 다시 시도하세요.",
    err_rate_limited: "GitHub API의 임시 속도 제한에 도달했습니다. 잠시 후 다시 시도하거나 GITHUB_TOKEN을 설정해 제한을 높이세요.",
    err_upstream_tpl: "지금 GitHub에 연결할 수 없습니다: {detail}",
    err_forbidden: "GitHub가 요청을 거부했습니다(403).",
    err_status_tpl: "GitHub가 상태 {status}(으)로 응답했습니다",
    err_bad_response_tpl: "GitHub 응답을 이해할 수 없습니다: {detail}",
    err_api_repo_required: "repo 매개변수가 필요합니다. 예: /api/analyze?repo=gofiber/fiber",
};

/// الحكم وشرحه حسب الدرجة واللغة.
pub fn verdict_for(score: u8, lang: Lang) -> (&'static str, &'static str) {
    match (score, lang) {
        (80..=100, Lang::Ar) => ("نابض بقوة", "مشروع حيّ ونشط: مجتمع حاضر وصيانة مستمرة. إشارة مطمئنة للاعتماد عليه أو المساهمة فيه."),
        (60..=79, Lang::Ar) => ("حي", "المشروع يعمل ويتحرك، مع بعض الجوانب التي تستحق المراقبة قبل الاعتماد الكامل عليه."),
        (40..=59, Lang::Ar) => ("يتباطأ", "إشارات الحياة موجودة لكنها ضعيفة أو غير منتظمة. ادرس المخاطر أدناه قبل البناء عليه."),
        (_, Lang::Ar) => ("يحتضر", "نشاط شبه متوقف أو مجتمع غائب. الاعتماد عليه مخاطرة ما لم تكن مستعدًا لصيانته بنفسك."),
        (80..=100, Lang::En) => ("Pulsing strong", "A living, active project: a present community and continuous maintenance. A reassuring signal to depend on it or contribute to it."),
        (60..=79, Lang::En) => ("Alive", "The project works and moves, with some aspects worth watching before fully depending on it."),
        (40..=59, Lang::En) => ("Slowing down", "Signs of life exist but are weak or irregular. Study the risks below before building on it."),
        (_, Lang::En) => ("Fading", "Activity is nearly stopped or the community is absent. Depending on it is a risk unless you are ready to maintain it yourself."),
        (80..=100, Lang::Zh) => ("强劲跳动", "一个鲜活、活跃的项目：社区在场，维护持续。无论依赖它还是为它贡献，都是令人安心的信号。"),
        (60..=79, Lang::Zh) => ("存活", "项目在运转、在前进，但在完全依赖它之前，有些方面值得留意。"),
        (40..=59, Lang::Zh) => ("正在放缓", "有生命迹象，但微弱或不规律。在它之上构建之前，先研究下面的风险。"),
        (_, Lang::Zh) => ("奄奄一息", "活动几乎停滞，或社区缺席。除非你准备自己维护它，否则依赖它是一种风险。"),
        (80..=100, Lang::Ko) => ("강하게 뛰는 중", "살아 있고 활발한 프로젝트입니다. 커뮤니티가 존재하고 유지보수가 이어집니다. 의존하거나 기여하기에 안심되는 신호입니다."),
        (60..=79, Lang::Ko) => ("살아 있음", "프로젝트가 작동하고 움직이고 있지만, 완전히 의존하기 전에 지켜볼 측면이 있습니다."),
        (40..=59, Lang::Ko) => ("느려지는 중", "생명의 신호는 있지만 약하거나 불규칙합니다. 그 위에 구축하기 전에 아래 위험을 살펴보세요."),
        (_, Lang::Ko) => ("꺼져 가는 중", "활동이 거의 멈췄거나 커뮤니티가 없습니다. 직접 유지보수할 준비가 없다면 의존하는 것은 위험합니다."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_language_codes() {
        assert_eq!(Lang::parse("en"), Some(Lang::En));
        assert_eq!(Lang::parse("ar-EG"), Some(Lang::Ar));
        assert_eq!(Lang::parse("zh-CN"), Some(Lang::Zh));
        assert_eq!(Lang::parse("ko_KR"), Some(Lang::Ko));
        assert_eq!(Lang::parse("fr"), None);
    }

    #[test]
    fn accept_language_prefers_supported_by_quality() {
        assert_eq!(
            Lang::from_accept_language("fr-FR,ko-KR;q=0.9,en;q=0.8"),
            Some(Lang::Ko)
        );
        assert_eq!(
            Lang::from_accept_language("en-US,en;q=0.9"),
            Some(Lang::En)
        );
        assert_eq!(Lang::from_accept_language("fr-FR,de;q=0.8"), None);
    }

    #[test]
    fn verdicts_exist_in_all_languages() {
        for lang in Lang::ALL {
            for score in [90u8, 70, 50, 10] {
                let (v, d) = verdict_for(score, lang);
                assert!(!v.is_empty() && !d.is_empty());
            }
        }
        assert_eq!(verdict_for(90, Lang::En).0, "Pulsing strong");
        assert_eq!(verdict_for(90, Lang::Ar).0, "نابض بقوة");
    }
}
