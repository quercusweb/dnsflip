//! Traductions de l'interface (18 langues).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Fr,
    En,
    Zh,
    Ru,
    It,
    Es,
    Pt,
    De,
    Ja,
    Ar,
    Nl,
    Sv,
    No,
    Pl,
    Uk,
    El,
    Bg,
    Tr,
}

impl Lang {
    /// Langues qui s'écrivent de droite à gauche (interface en miroir).
    pub fn is_rtl(self) -> bool {
        matches!(self, Lang::Ar)
    }

    pub const ALL: [Lang; 18] = [
        Lang::Fr, Lang::En, Lang::Zh, Lang::Ru, Lang::It, Lang::Es, Lang::Pt, Lang::De, Lang::Ja, Lang::Ar,
        Lang::Nl, Lang::Sv, Lang::No, Lang::Pl, Lang::Uk, Lang::El, Lang::Bg, Lang::Tr,
    ];

    pub fn idx(self) -> usize {
        self as usize
    }

    /// Code court affiché dans le sélecteur.
    pub fn code(self) -> &'static str {
        ["FR", "EN", "ZH", "RU", "IT", "ES", "PT", "DE", "JA", "AR", "NL", "SV", "NO", "PL", "UK", "EL", "BG", "TR"][self.idx()]
    }

    /// Nom de la langue dans sa propre langue.
    pub fn native(self) -> &'static str {
        [
            "Français", "English", "中文", "Русский", "Italiano", "Español", "Português", "Deutsch", "日本語", "العربية",
            "Nederlands", "Svenska", "Norsk", "Polski", "Українська", "Ελληνικά", "Български", "Türkçe",
        ][self.idx()]
    }

    /// Langue correspondant à un identifiant de locale (« fr-FR », « zh_CN », « pt-BR »…).
    pub fn from_locale(locale: &str) -> Option<Lang> {
        let l = locale.to_ascii_lowercase();
        let base = l.split(['-', '_', '.']).next().unwrap_or("");
        Some(match base {
            "fr" => Lang::Fr,
            "en" => Lang::En,
            "zh" => Lang::Zh,
            "ru" => Lang::Ru,
            "it" => Lang::It,
            "es" => Lang::Es,
            "pt" => Lang::Pt,
            "de" => Lang::De,
            "ja" => Lang::Ja,
            "ar" => Lang::Ar,
            "nl" => Lang::Nl,
            "sv" => Lang::Sv,
            "no" | "nb" | "nn" => Lang::No,
            "pl" => Lang::Pl,
            "uk" => Lang::Uk,
            "el" => Lang::El,
            "bg" => Lang::Bg,
            "tr" => Lang::Tr,
            _ => return None,
        })
    }

    /// Langue du système, ou l'anglais à défaut.
    pub fn detect() -> Lang {
        sys_locale::get_locales().find_map(|l| Lang::from_locale(&l)).unwrap_or(Lang::En)
    }
}

/// Un texte : fixe (nom de produit) ou traduit.
#[derive(Clone, Copy)]
pub enum Text {
    Raw(&'static str),
    T(Msg),
}

impl Text {
    pub fn get(self, lang: Lang) -> &'static str {
        match self {
            Text::Raw(s) => s,
            Text::T(m) => tr(lang, m),
        }
    }
}

pub fn tr(lang: Lang, msg: Msg) -> &'static str {
    TABLE[msg as usize][lang.idx()]
}

// Ordre des colonnes : fr, en, zh, ru, it, es, pt, de, ja, ar, nl, sv, no, pl, uk, el, bg, tr.
macro_rules! msgs {
    ($($k:ident => [$($t:expr),+ $(,)?]),+ $(,)?) => {
        #[derive(Clone, Copy, Debug)]
        pub enum Msg { $($k),+ }
        const TABLE: &[[&str; 18]] = &[ $([ $($t),+ ]),+ ];
        #[cfg(test)]
        const COUNT: usize = [$(stringify!($k)),+].len();
    };
}

msgs! {
    // ---- Interface
    CurrentDns => ["DNS actuel", "Current DNS", "当前 DNS", "Текущий DNS", "DNS attuale", "DNS actual", "DNS atual", "Aktuelles DNS", "現在の DNS", "DNS الحالي", "Huidige DNS", "Aktuell DNS", "Gjeldende DNS", "Bieżący DNS", "Поточний DNS", "Τρέχον DNS", "Текущ DNS", "Geçerli DNS"],
    Active => ["Actif", "Active", "已启用", "Активен", "Attivo", "Activo", "Ativo", "Aktiv", "有効", "نشط", "Actief", "Aktiv", "Aktiv", "Aktywny", "Активний", "Ενεργό", "Активен", "Etkin"],
    Manual => ["Manuel", "Manual", "手动", "Вручную", "Manuale", "Manual", "Manual", "Manuell", "手動", "يدوي", "Handmatig", "Manuell", "Manuell", "Ręcznie", "Вручну", "Χειροκίνητα", "Ръчно", "Manuel"],
    Automatic => ["Automatique", "Automatic", "自动", "Автоматически", "Automatico", "Automático", "Automático", "Automatisch", "自動", "تلقائي", "Automatisch", "Automatisk", "Automatisk", "Automatyczny", "Автоматично", "Αυτόματο", "Автоматично", "Otomatik"],
    Custom => ["Personnalisé", "Custom", "自定义", "Пользовательский", "Personalizzato", "Personalizado", "Personalizado", "Benutzerdefiniert", "カスタム", "مخصص", "Aangepast", "Anpassad", "Egendefinert", "Niestandardowy", "Власний", "Προσαρμοσμένο", "Персонализиран", "Özel"],
    FromNetwork => ["Fourni par votre réseau (DHCP)", "Provided by your network (DHCP)", "由您的网络提供 (DHCP)", "Предоставляется вашей сетью (DHCP)", "Fornito dalla tua rete (DHCP)", "Proporcionado por tu red (DHCP)", "Fornecido pela sua rede (DHCP)", "Von Ihrem Netzwerk bereitgestellt (DHCP)", "ネットワークから提供 (DHCP)", "مقدم من شبكتك (DHCP)", "Geleverd door uw netwerk (DHCP)", "Tillhandahålls av ditt nätverk (DHCP)", "Levert av nettverket ditt (DHCP)", "Dostarczany przez Twoją sieć (DHCP)", "Надається вашою мережею (DHCP)", "Παρέχεται από το δίκτυό σας (DHCP)", "Предоставя се от вашата мрежа (DHCP)", "Ağınız tarafından sağlanır (DHCP)"],
    IncludeIpv6 => ["Inclure IPv6", "Include IPv6", "包含 IPv6", "Включить IPv6", "Includi IPv6", "Incluir IPv6", "Incluir IPv6", "IPv6 einbeziehen", "IPv6 を含める", "تضمين IPv6", "IPv6 opnemen", "Inkludera IPv6", "Inkluder IPv6", "Uwzględnij IPv6", "Включити IPv6", "Συμπερίληψη IPv6", "Включи IPv6", "IPv6'yı dahil et"],
    Providers => ["Fournisseurs", "Providers", "服务商", "Провайдеры", "Provider", "Proveedores", "Provedores", "Anbieter", "プロバイダー", "المزودون", "Aanbieders", "Leverantörer", "Leverandører", "Dostawcy", "Провайдери", "Πάροχοι", "Доставчици", "Sağlayıcılar"],
    All => ["Tous", "All", "全部", "Все", "Tutti", "Todos", "Todos", "Alle", "すべて", "الكل", "Alle", "Alla", "Alle", "Wszystkie", "Усі", "Όλα", "Всички", "Tümü"],
    KindOpen => ["Sans filtrage", "Unfiltered", "无过滤", "Без фильтрации", "Senza filtri", "Sin filtrado", "Sem filtragem", "Ungefiltert", "フィルターなし", "بدون تصفية", "Ongefilterd", "Ofiltrerad", "Ufiltrert", "Bez filtrowania", "Без фільтрації", "Χωρίς φιλτράρισμα", "Без филтриране", "Filtresiz"],
    KindProtection => ["Protection", "Protection", "防护", "Защита", "Protezione", "Protección", "Proteção", "Schutz", "保護", "حماية", "Bescherming", "Skydd", "Beskyttelse", "Ochrona", "Захист", "Προστασία", "Защита", "Koruma"],
    KindFamily => ["Famille", "Family", "家庭", "Семья", "Famiglia", "Familia", "Família", "Familie", "ファミリー", "العائلة", "Gezin", "Familj", "Familie", "Rodzina", "Сім'я", "Οικογένεια", "Семейство", "Aile"],
    Apply => ["Appliquer", "Apply", "应用", "Применить", "Applica", "Aplicar", "Aplicar", "Anwenden", "適用", "تطبيق", "Toepassen", "Tillämpa", "Bruk", "Zastosuj", "Застосувати", "Εφαρμογή", "Приложи", "Uygula"],
    Revert => ["Revenir au DNS par défaut", "Revert to default DNS", "恢复默认 DNS", "Вернуть DNS по умолчанию", "Ripristina il DNS predefinito", "Volver al DNS predeterminado", "Voltar ao DNS padrão", "Zurück zum Standard-DNS", "既定の DNS に戻す", "العودة إلى DNS الافتراضي", "Terug naar standaard-DNS", "Återgå till standard-DNS", "Tilbake til standard DNS", "Przywróć domyślny DNS", "Повернути DNS за замовчуванням", "Επαναφορά στο προεπιλεγμένο DNS", "Връщане към DNS по подразбиране", "Varsayılan DNS'e dön"],
    UpdateAvail => ["Mise à jour disponible", "Update available", "有新版本", "Доступно обновление", "Aggiornamento disponibile", "Actualización disponible", "Atualização disponível", "Update verfügbar", "アップデートあり", "تحديث متاح", "Update beschikbaar", "Uppdatering tillgänglig", "Oppdatering tilgjengelig", "Dostępna aktualizacja", "Доступне оновлення", "Διαθέσιμη ενημέρωση", "Налична актуализация", "Güncelleme var"],
    // ---- Noms de variantes
    NameStandard => ["Standard", "Standard", "标准", "Стандартный", "Standard", "Estándar", "Padrão", "Standard", "標準", "قياسي", "Standaard", "Standard", "Standard", "Standardowy", "Стандартний", "Τυπικό", "Стандартен", "Standart"],
    NameSecurity => ["Sécurité", "Security", "安全", "Безопасность", "Sicurezza", "Seguridad", "Segurança", "Sicherheit", "セキュリティ", "الأمان", "Beveiliging", "Säkerhet", "Sikkerhet", "Bezpieczeństwo", "Безпека", "Ασφάλεια", "Сигурност", "Güvenlik"],
    NameFamily => ["Famille", "Family", "家庭", "Семейный", "Famiglia", "Familia", "Família", "Familie", "ファミリー", "العائلة", "Gezin", "Familj", "Familie", "Rodzinny", "Сімейний", "Οικογενειακό", "Семеен", "Aile"],
    NameRecommended => ["Recommandé", "Recommended", "推荐", "Рекомендуемый", "Consigliato", "Recomendado", "Recomendado", "Empfohlen", "推奨", "موصى به", "Aanbevolen", "Rekommenderad", "Anbefalt", "Zalecany", "Рекомендований", "Προτεινόμενο", "Препоръчан", "Önerilen"],
    NameNoBlocking => ["Sans blocage", "No blocking", "不拦截", "Без блокировки", "Senza blocco", "Sin bloqueo", "Sem bloqueio", "Ohne Blockierung", "ブロックなし", "بدون حظر", "Geen blokkering", "Ingen blockering", "Ingen blokkering", "Bez blokowania", "Без блокування", "Χωρίς αποκλεισμό", "Без блокиране", "Engelleme yok"],
    NameWithEcs => ["Avec ECS", "With ECS", "带 ECS", "С ECS", "Con ECS", "Con ECS", "Com ECS", "Mit ECS", "ECS あり", "مع ECS", "Met ECS", "Med ECS", "Med ECS", "Z ECS", "З ECS", "Με ECS", "С ECS", "ECS ile"],
    NameDefault => ["Par défaut", "Default", "默认", "По умолчанию", "Predefinito", "Predeterminado", "Padrão", "Standardmäßig", "デフォルト", "افتراضي", "Standaard", "Standard", "Standard", "Domyślny", "За замовчуванням", "Προεπιλογή", "По подразбиране", "Varsayılan"],
    // ---- Descriptions de variantes
    DescNoFilter => ["Sans filtrage", "No filtering", "无过滤", "Без фильтрации", "Nessun filtro", "Sin filtrado", "Sem filtragem", "Keine Filterung", "フィルターなし", "بدون تصفية", "Geen filtering", "Ingen filtrering", "Ingen filtrering", "Bez filtrowania", "Без фільтрації", "Χωρίς φιλτράρισμα", "Без филтриране", "Filtreleme yok"],
    DescMalware => ["Bloque les malwares", "Blocks malware", "拦截恶意软件", "Блокирует вредоносное ПО", "Blocca i malware", "Bloquea malware", "Bloqueia malware", "Blockiert Malware", "マルウェアをブロック", "يحظر البرامج الضارة", "Blokkeert malware", "Blockerar skadlig kod", "Blokkerer skadevare", "Blokuje złośliwe oprogramowanie", "Блокує шкідливе ПЗ", "Αποκλείει κακόβουλο λογισμικό", "Блокира злонамерен софтуер", "Kötü amaçlı yazılımı engeller"],
    DescMalwareAdult => ["Bloque malwares et contenu adulte", "Blocks malware and adult content", "拦截恶意软件和成人内容", "Блокирует вредоносное ПО и контент для взрослых", "Blocca malware e contenuti per adulti", "Bloquea malware y contenido para adultos", "Bloqueia malware e conteúdo adulto", "Blockiert Malware und Inhalte für Erwachsene", "マルウェアとアダルトコンテンツをブロック", "يحظر البرامج الضارة والمحتوى للبالغين", "Blokkeert malware en inhoud voor volwassenen", "Blockerar skadlig kod och vuxeninnehåll", "Blokkerer skadevare og voksent innhold", "Blokuje złośliwe oprogramowanie i treści dla dorosłych", "Блокує шкідливе ПЗ і контент для дорослих", "Αποκλείει κακόβουλο λογισμικό και περιεχόμενο για ενήλικες", "Блокира злонамерен софтуер и съдържание за възрастни", "Kötü amaçlı yazılımı ve yetişkin içeriğini engeller"],
    DescMalwareDnssec => ["Blocage des malwares, DNSSEC", "Malware blocking, DNSSEC", "拦截恶意软件，DNSSEC", "Блокировка вредоносного ПО, DNSSEC", "Blocco dei malware, DNSSEC", "Bloqueo de malware, DNSSEC", "Bloqueio de malware, DNSSEC", "Malware-Blockierung, DNSSEC", "マルウェアのブロック、DNSSEC", "حظر البرامج الضارة، DNSSEC", "Malwareblokkering, DNSSEC", "Blockering av skadlig kod, DNSSEC", "Blokkering av skadevare, DNSSEC", "Blokowanie złośliwego oprogramowania, DNSSEC", "Блокування шкідливого ПЗ, DNSSEC", "Αποκλεισμός κακόβουλου λογισμικού, DNSSEC", "Блокиране на злонамерен софтуер, DNSSEC", "Kötü amaçlı yazılım engelleme, DNSSEC"],
    DescDnssec => ["Sans filtrage, DNSSEC", "No filtering, DNSSEC", "无过滤，DNSSEC", "Без фильтрации, DNSSEC", "Nessun filtro, DNSSEC", "Sin filtrado, DNSSEC", "Sem filtragem, DNSSEC", "Keine Filterung, DNSSEC", "フィルターなし、DNSSEC", "بدون تصفية، DNSSEC", "Geen filtering, DNSSEC", "Ingen filtrering, DNSSEC", "Ingen filtrering, DNSSEC", "Bez filtrowania, DNSSEC", "Без фільтрації, DNSSEC", "Χωρίς φιλτράρισμα, DNSSEC", "Без филтриране, DNSSEC", "Filtreleme yok, DNSSEC"],
    DescEcs => ["Blocage + EDNS Client Subnet (CDN)", "Blocking + EDNS Client Subnet (CDN)", "拦截 + EDNS 客户端子网 (CDN)", "Блокировка + EDNS Client Subnet (CDN)", "Blocco + EDNS Client Subnet (CDN)", "Bloqueo + EDNS Client Subnet (CDN)", "Bloqueio + EDNS Client Subnet (CDN)", "Blockierung + EDNS Client Subnet (CDN)", "ブロック + EDNS Client Subnet (CDN)", "الحظر + EDNS Client Subnet (CDN)", "Blokkering + EDNS Client Subnet (CDN)", "Blockering + EDNS Client Subnet (CDN)", "Blokkering + EDNS Client Subnet (CDN)", "Blokowanie + EDNS Client Subnet (CDN)", "Блокування + EDNS Client Subnet (CDN)", "Αποκλεισμός + EDNS Client Subnet (CDN)", "Блокиране + EDNS Client Subnet (CDN)", "Engelleme + EDNS Client Subnet (CDN)"],
    DescAds => ["Bloque pubs, traqueurs et phishing", "Blocks ads, trackers and phishing", "拦截广告、跟踪器和网络钓鱼", "Блокирует рекламу, трекеры и фишинг", "Blocca pubblicità, tracker e phishing", "Bloquea anuncios, rastreadores y phishing", "Bloqueia anúncios, rastreadores e phishing", "Blockiert Werbung, Tracker und Phishing", "広告、トラッカー、フィッシングをブロック", "يحظر الإعلانات وأدوات التتبع والتصيد الاحتيالي", "Blokkeert advertenties, trackers en phishing", "Blockerar annonser, spårare och nätfiske", "Blokkerer reklame, sporere og phishing", "Blokuje reklamy, trackery i phishing", "Блокує рекламу, трекери та фішинг", "Αποκλείει διαφημίσεις, ιχνηλάτες και ηλεκτρονικό ψάρεμα", "Блокира реклами, тракери и фишинг", "Reklamları, izleyicileri ve kimlik avını engeller"],
    DescNoBlock => ["Aucun blocage", "Nothing blocked", "不拦截任何内容", "Ничего не блокируется", "Nessun blocco", "Sin bloqueos", "Sem bloqueios", "Keine Blockierung", "何もブロックしない", "لا يحظر شيئًا", "Niets geblokkeerd", "Inget blockeras", "Ingenting blokkeres", "Nic nie jest blokowane", "Нічого не блокується", "Δεν αποκλείεται τίποτα", "Нищо не се блокира", "Hiçbir şey engellenmez"],
    DescAdsAdult => ["Par défaut + contenu adulte", "Default + adult content", "默认 + 成人内容", "По умолчанию + контент для взрослых", "Predefinito + contenuti per adulti", "Predeterminado + contenido para adultos", "Padrão + conteúdo adulto", "Standard + Inhalte für Erwachsene", "デフォルト + アダルトコンテンツ", "الافتراضي + المحتوى للبالغين", "Standaard + inhoud voor volwassenen", "Standard + vuxeninnehåll", "Standard + voksent innhold", "Domyślny + treści dla dorosłych", "За замовчуванням + контент для дорослих", "Προεπιλογή + περιεχόμενο για ενήλικες", "По подразбиране + съдържание за възрастни", "Varsayılan + yetişkin içeriği"],
    DescHome => ["Protection de base (filtres personnalisables avec compte)", "Basic protection (customizable filters with an account)", "基础防护（登录账户后可自定义过滤）", "Базовая защита (настраиваемые фильтры с аккаунтом)", "Protezione di base (filtri personalizzabili con account)", "Protección básica (filtros personalizables con cuenta)", "Proteção básica (filtros personalizáveis com conta)", "Basisschutz (anpassbare Filter mit Konto)", "基本的な保護（アカウントでフィルターをカスタマイズ可能）", "حماية أساسية (مرشحات قابلة للتخصيص مع حساب)", "Basisbescherming (aanpasbare filters met een account)", "Grundskydd (anpassningsbara filter med konto)", "Grunnleggende beskyttelse (tilpassbare filtre med konto)", "Podstawowa ochrona (konfigurowalne filtry po zalogowaniu)", "Базовий захист (налаштовувані фільтри з обліковим записом)", "Βασική προστασία (προσαρμόσιμα φίλτρα με λογαριασμό)", "Основна защита (персонализирани филтри с акаунт)", "Temel koruma (hesapla özelleştirilebilir filtreler)"],
    DescAdult => ["Bloque le contenu adulte", "Blocks adult content", "拦截成人内容", "Блокирует контент для взрослых", "Blocca i contenuti per adulti", "Bloquea contenido para adultos", "Bloqueia conteúdo adulto", "Blockiert Inhalte für Erwachsene", "アダルトコンテンツをブロック", "يحظر المحتوى للبالغين", "Blokkeert inhoud voor volwassenen", "Blockerar vuxeninnehåll", "Blokkerer voksent innhold", "Blokuje treści dla dorosłych", "Блокує контент для дорослих", "Αποκλείει περιεχόμενο για ενήλικες", "Блокира съдържание за възрастни", "Yetişkin içeriğini engeller"],
    DescMalwarePhishing => ["Bloque malwares et phishing", "Blocks malware and phishing", "拦截恶意软件和网络钓鱼", "Блокирует вредоносное ПО и фишинг", "Blocca malware e phishing", "Bloquea malware y phishing", "Bloqueia malware e phishing", "Blockiert Malware und Phishing", "マルウェアとフィッシングをブロック", "يحظر البرامج الضارة والتصيد الاحتيالي", "Blokkeert malware en phishing", "Blockerar skadlig kod och nätfiske", "Blokkerer skadevare og phishing", "Blokuje złośliwe oprogramowanie i phishing", "Блокує шкідливе ПЗ та фішинг", "Αποκλείει κακόβουλο λογισμικό και ηλεκτρονικό ψάρεμα", "Блокира злонамерен софтуер и фишинг", "Kötü amaçlı yazılımı ve kimlik avını engeller"],
    DescAdultThreats => ["Bloque contenu adulte et menaces", "Blocks adult content and threats", "拦截成人内容和威胁", "Блокирует контент для взрослых и угрозы", "Blocca contenuti per adulti e minacce", "Bloquea contenido para adultos y amenazas", "Bloqueia conteúdo adulto e ameaças", "Blockiert Inhalte für Erwachsene und Bedrohungen", "アダルトコンテンツと脅威をブロック", "يحظر المحتوى للبالغين والتهديدات", "Blokkeert inhoud voor volwassenen en bedreigingen", "Blockerar vuxeninnehåll och hot", "Blokkerer voksent innhold og trusler", "Blokuje treści dla dorosłych i zagrożenia", "Блокує контент для дорослих та загрози", "Αποκλείει περιεχόμενο για ενήλικες και απειλές", "Блокира съдържание за възрастни и заплахи", "Yetişkin içeriğini ve tehditleri engeller"],
    DescStrongFilter => ["Filtre renforcé + SafeSearch", "Strict filter + SafeSearch", "严格过滤 + SafeSearch", "Строгий фильтр + SafeSearch", "Filtro rigoroso + SafeSearch", "Filtro estricto + SafeSearch", "Filtro rigoroso + SafeSearch", "Strenger Filter + SafeSearch", "強力なフィルター + SafeSearch", "تصفية صارمة + SafeSearch", "Strenge filter + SafeSearch", "Strikt filter + SafeSearch", "Strengt filter + SafeSearch", "Rygorystyczny filtr + SafeSearch", "Суворий фільтр + SafeSearch", "Αυστηρό φίλτρο + SafeSearch", "Строг филтър + SafeSearch", "Sıkı filtre + SafeSearch"],
    DescProtectionAdult => ["Protection + contenu adulte", "Protection + adult content", "防护 + 成人内容", "Защита + контент для взрослых", "Protezione + contenuti per adulti", "Protección + contenido para adultos", "Proteção + conteúdo adulto", "Schutz + Inhalte für Erwachsene", "保護 + アダルトコンテンツ", "حماية + المحتوى للبالغين", "Bescherming + inhoud voor volwassenen", "Skydd + vuxeninnehåll", "Beskyttelse + voksent innhold", "Ochrona + treści dla dorosłych", "Захист + контент для дорослих", "Προστασία + περιεχόμενο για ενήλικες", "Защита + съдържание за възрастни", "Koruma + yetişkin içeriği"],
    DescDangerousSites => ["Protection contre les sites dangereux", "Protection against dangerous sites", "防范危险网站", "Защита от опасных сайтов", "Protezione dai siti pericolosi", "Protección contra sitios peligrosos", "Proteção contra sites perigosos", "Schutz vor gefährlichen Websites", "危険なサイトからの保護", "حماية من المواقع الخطرة", "Bescherming tegen gevaarlijke websites", "Skydd mot farliga webbplatser", "Beskyttelse mot farlige nettsteder", "Ochrona przed niebezpiecznymi witrynami", "Захист від небезпечних сайтів", "Προστασία από επικίνδυνους ιστότοπους", "Защита от опасни сайтове", "Tehlikeli sitelere karşı koruma"],
    DescFamilyFilter => ["Filtrage familial", "Family filtering", "家庭过滤", "Семейная фильтрация", "Filtro famiglia", "Filtrado familiar", "Filtragem familiar", "Familienfilter", "ファミリーフィルター", "تصفية عائلية", "Gezinsfilter", "Familjefilter", "Familiefilter", "Filtr rodzinny", "Сімейна фільтрація", "Οικογενειακό φιλτράρισμα", "Семейно филтриране", "Aile filtresi"],
    DescSingleServer => ["Sans filtrage (un seul serveur)", "No filtering (single server)", "无过滤（仅一个服务器）", "Без фильтрации (один сервер)", "Nessun filtro (un solo server)", "Sin filtrado (un solo servidor)", "Sem filtragem (um só servidor)", "Keine Filterung (nur ein Server)", "フィルターなし（サーバー 1 台のみ）", "بدون تصفية (خادم واحد)", "Geen filtering (één server)", "Ingen filtrering (en enda server)", "Ingen filtrering (én server)", "Bez filtrowania (jeden serwer)", "Без фільтрації (один сервер)", "Χωρίς φιλτράρισμα (ένας διακομιστής)", "Без филтриране (един сървър)", "Filtreleme yok (tek sunucu)"],
    DescSecurityFilter => ["Filtrage de sécurité", "Security filtering", "安全过滤", "Фильтрация безопасности", "Filtro di sicurezza", "Filtrado de seguridad", "Filtragem de segurança", "Sicherheitsfilter", "セキュリティフィルター", "تصفية الأمان", "Beveiligingsfilter", "Säkerhetsfilter", "Sikkerhetsfilter", "Filtr bezpieczeństwa", "Фільтрація безпеки", "Φίλτρο ασφαλείας", "Филтър за сигурност", "Güvenlik filtresi"],
    // ---- Slogans des fournisseurs
    TagCloudflare => ["Rapide et respectueux de la vie privée", "Fast and privacy-friendly", "快速且注重隐私", "Быстрый и бережно относится к приватности", "Veloce e rispettoso della privacy", "Rápido y respetuoso con la privacidad", "Rápido e respeitador da privacidade", "Schnell und datenschutzfreundlich", "高速でプライバシーに配慮", "سريع ويحترم الخصوصية", "Snel en privacyvriendelijk", "Snabb och integritetsvänlig", "Rask og personvernvennlig", "Szybki i dbający o prywatność", "Швидкий і дбає про приватність", "Γρήγορο και φιλικό προς την ιδιωτικότητα", "Бърз и съобразен с поверителността", "Hızlı ve gizlilik dostu"],
    TagGoogle => ["DNS public, fiable et universel", "Public DNS, reliable and universal", "公共 DNS，可靠且通用", "Публичный DNS, надёжный и универсальный", "DNS pubblico, affidabile e universale", "DNS público, fiable y universal", "DNS público, confiável e universal", "Öffentliches DNS, zuverlässig und universell", "信頼性の高い汎用パブリック DNS", "DNS عام موثوق وشامل", "Openbare DNS, betrouwbaar en universeel", "Offentlig DNS, pålitlig och universell", "Offentlig DNS, pålitelig og universell", "Publiczny DNS, niezawodny i uniwersalny", "Публічний DNS, надійний і універсальний", "Δημόσιο DNS, αξιόπιστο και καθολικό", "Публичен DNS, надежден и универсален", "Genel DNS, güvenilir ve evrensel"],
    TagQuad9 => ["Bloque les domaines malveillants", "Blocks malicious domains", "拦截恶意域名", "Блокирует вредоносные домены", "Blocca i domini dannosi", "Bloquea dominios maliciosos", "Bloqueia domínios maliciosos", "Blockiert schädliche Domains", "悪意のあるドメインをブロック", "يحظر النطاقات الضارة", "Blokkeert schadelijke domeinen", "Blockerar skadliga domäner", "Blokkerer skadelige domener", "Blokuje szkodliwe domeny", "Блокує шкідливі домени", "Αποκλείει κακόβουλους τομείς", "Блокира злонамерени домейни", "Zararlı alan adlarını engeller"],
    TagAdguard => ["Bloque publicités et traqueurs", "Blocks ads and trackers", "拦截广告和跟踪器", "Блокирует рекламу и трекеры", "Blocca pubblicità e tracker", "Bloquea anuncios y rastreadores", "Bloqueia anúncios e rastreadores", "Blockiert Werbung und Tracker", "広告とトラッカーをブロック", "يحظر الإعلانات وأدوات التتبع", "Blokkeert advertenties en trackers", "Blockerar annonser och spårare", "Blokkerer reklame og sporere", "Blokuje reklamy i trackery", "Блокує рекламу та трекери", "Αποκλείει διαφημίσεις και ιχνηλάτες", "Блокира реклами и тракери", "Reklamları ve izleyicileri engeller"],
    TagOpendns => ["Cisco, filtrage de sécurité", "Cisco, security filtering", "思科，安全过滤", "Cisco, фильтрация безопасности", "Cisco, filtro di sicurezza", "Cisco, filtrado de seguridad", "Cisco, filtragem de segurança", "Cisco, Sicherheitsfilter", "Cisco、セキュリティフィルター", "سيسكو، تصفية الأمان", "Cisco, beveiligingsfilter", "Cisco, säkerhetsfilter", "Cisco, sikkerhetsfilter", "Cisco, filtr bezpieczeństwa", "Cisco, фільтрація безпеки", "Cisco, φίλτρο ασφαλείας", "Cisco, филтър за сигурност", "Cisco, güvenlik filtresi"],
    TagCleanbrowsing => ["Filtrage famille et sécurité", "Family and security filtering", "家庭与安全过滤", "Семейная фильтрация и безопасность", "Filtro famiglia e sicurezza", "Filtrado familiar y de seguridad", "Filtragem familiar e de segurança", "Familien- und Sicherheitsfilter", "ファミリーとセキュリティのフィルター", "تصفية عائلية وأمنية", "Gezins- en beveiligingsfilter", "Familje- och säkerhetsfilter", "Familie- og sikkerhetsfilter", "Filtr rodzinny i bezpieczeństwa", "Сімейна фільтрація та безпека", "Οικογενειακό φιλτράρισμα και ασφάλεια", "Семейно филтриране и сигурност", "Aile ve güvenlik filtresi"],
    TagCira => ["Résolveur canadien à but non lucratif", "Canadian non-profit resolver", "加拿大非营利解析服务", "Канадский некоммерческий резолвер", "Resolver canadese senza scopo di lucro", "Resolutor canadiense sin ánimo de lucro", "Resolvedor canadense sem fins lucrativos", "Kanadischer gemeinnütziger Resolver", "カナダの非営利リゾルバー", "محلل DNS كندي غير ربحي", "Canadese non-profit resolver", "Kanadensisk ideell resolver", "Kanadisk ideell resolver", "Kanadyjski niekomercyjny resolver", "Канадський неприбутковий резолвер", "Καναδικός μη κερδοσκοπικός resolver", "Канадски нестопански резолвер", "Kanada merkezli kâr amacı gütmeyen çözümleyici"],
    TagYandex => ["Résolveur de Yandex", "Yandex resolver", "Yandex 解析服务", "Резолвер Яндекса", "Resolver di Yandex", "Resolutor de Yandex", "Resolvedor da Yandex", "Yandex-Resolver", "Yandex のリゾルバー", "محلل DNS من Yandex", "Yandex-resolver", "Yandex resolver", "Yandex-resolver", "Resolver Yandex", "Резолвер Яндекса", "Resolver της Yandex", "Резолвер на Yandex", "Yandex çözümleyicisi"],
    TagControld => ["Résolveur non filtrant", "Non-filtering resolver", "无过滤解析服务", "Резолвер без фильтрации", "Resolver senza filtri", "Resolutor sin filtrado", "Resolvedor sem filtragem", "Resolver ohne Filter", "フィルターなしのリゾルバー", "محلل DNS بدون تصفية", "Resolver zonder filtering", "Resolver utan filtrering", "Resolver uten filtrering", "Resolver bez filtrowania", "Резолвер без фільтрації", "Resolver χωρίς φιλτράρισμα", "Резолвер без филтриране", "Filtresiz çözümleyici"],
    TagDnssb => ["Résolveur public indépendant", "Independent public resolver", "独立公共解析服务", "Независимый публичный резолвер", "Resolver pubblico indipendente", "Resolutor público independiente", "Resolvedor público independente", "Unabhängiger öffentlicher Resolver", "独立系のパブリックリゾルバー", "محلل DNS عام مستقل", "Onafhankelijke openbare resolver", "Oberoende offentlig resolver", "Uavhengig offentlig resolver", "Niezależny publiczny resolver", "Незалежний публічний резолвер", "Ανεξάρτητος δημόσιος resolver", "Независим публичен резолвер", "Bağımsız genel çözümleyici"],
    TagDnswatch => ["Sans journalisation, sans filtrage", "No logging, no filtering", "无日志，无过滤", "Без журналов и фильтрации", "Nessun log, nessun filtro", "Sin registros, sin filtrado", "Sem registos, sem filtragem", "Keine Protokollierung, keine Filterung", "ログなし、フィルターなし", "بدون سجلات، بدون تصفية", "Geen logging, geen filtering", "Ingen loggning, ingen filtrering", "Ingen logging, ingen filtrering", "Bez logów, bez filtrowania", "Без журналів, без фільтрації", "Χωρίς αρχεία καταγραφής, χωρίς φιλτράρισμα", "Без регистри, без филтриране", "Günlük yok, filtreleme yok"],
    TagHe => ["Résolveur de l'opérateur HE.net", "Resolver of the HE.net operator", "HE.net 运营商的解析服务", "Резолвер оператора HE.net", "Resolver dell'operatore HE.net", "Resolutor del operador HE.net", "Resolvedor do operador HE.net", "Resolver des Betreibers HE.net", "HE.net 事業者のリゾルバー", "محلل DNS لمشغّل HE.net", "Resolver van de HE.net-provider", "Resolver från HE.net-operatören", "Resolver fra HE.net-operatøren", "Resolver operatora HE.net", "Резолвер оператора HE.net", "Resolver του παρόχου HE.net", "Резолвер на оператора HE.net", "HE.net operatörünün çözümleyicisi"],
    TagComodo => ["Secure DNS (usage personnel)", "Secure DNS (personal use)", "Secure DNS（个人使用）", "Secure DNS (для личного использования)", "Secure DNS (uso personale)", "Secure DNS (uso personal)", "Secure DNS (uso pessoal)", "Secure DNS (private Nutzung)", "Secure DNS（個人利用）", "Secure DNS (للاستخدام الشخصي)", "Secure DNS (persoonlijk gebruik)", "Secure DNS (personligt bruk)", "Secure DNS (personlig bruk)", "Secure DNS (użytek osobisty)", "Secure DNS (для особистого використання)", "Secure DNS (προσωπική χρήση)", "Secure DNS (лична употреба)", "Secure DNS (kişisel kullanım)"],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_complete() {
        assert_eq!(TABLE.len(), COUNT);
        for row in TABLE {
            for cell in row {
                assert!(!cell.trim().is_empty());
            }
        }
    }

    #[test]
    fn locale_mapping() {
        assert_eq!(Lang::from_locale("fr-FR"), Some(Lang::Fr));
        assert_eq!(Lang::from_locale("zh_CN.UTF-8"), Some(Lang::Zh));
        assert_eq!(Lang::from_locale("pt-BR"), Some(Lang::Pt));
        assert_eq!(Lang::from_locale("ja-JP"), Some(Lang::Ja));
        assert_eq!(Lang::from_locale("nb-NO"), Some(Lang::No));
        assert_eq!(Lang::from_locale("ko-KR"), None);
        assert_eq!(Lang::ALL.len(), 18);
        for (i, l) in Lang::ALL.iter().enumerate() {
            assert_eq!(l.idx(), i);
        }
    }
}
