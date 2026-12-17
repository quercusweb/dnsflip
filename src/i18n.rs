//! Traductions de l'interface (8 langues).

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
}

impl Lang {
    pub const ALL: [Lang; 8] = [Lang::Fr, Lang::En, Lang::Zh, Lang::Ru, Lang::It, Lang::Es, Lang::Pt, Lang::De];

    pub fn idx(self) -> usize {
        self as usize
    }

    /// Code court affiché dans le sélecteur.
    pub fn code(self) -> &'static str {
        ["FR", "EN", "ZH", "RU", "IT", "ES", "PT", "DE"][self.idx()]
    }

    /// Nom de la langue dans sa propre langue.
    pub fn native(self) -> &'static str {
        ["Français", "English", "中文", "Русский", "Italiano", "Español", "Português", "Deutsch"][self.idx()]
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

// Ordre des colonnes : fr, en, zh, ru, it, es, pt, de.
macro_rules! msgs {
    ($($k:ident => [$($t:expr),+ $(,)?]),+ $(,)?) => {
        #[derive(Clone, Copy, Debug)]
        pub enum Msg { $($k),+ }
        const TABLE: &[[&str; 8]] = &[ $([ $($t),+ ]),+ ];
        #[cfg(test)]
        const COUNT: usize = [$(stringify!($k)),+].len();
    };
}

msgs! {
    // ---- Interface
    CurrentDns => ["DNS actuel", "Current DNS", "当前 DNS", "Текущий DNS", "DNS attuale", "DNS actual", "DNS atual", "Aktuelles DNS"],
    Active => ["Actif", "Active", "已启用", "Активен", "Attivo", "Activo", "Ativo", "Aktiv"],
    Manual => ["Manuel", "Manual", "手动", "Вручную", "Manuale", "Manual", "Manual", "Manuell"],
    Automatic => ["Automatique", "Automatic", "自动", "Автоматически", "Automatico", "Automático", "Automático", "Automatisch"],
    Custom => ["Personnalisé", "Custom", "自定义", "Пользовательский", "Personalizzato", "Personalizado", "Personalizado", "Benutzerdefiniert"],
    FromNetwork => ["Fourni par votre réseau (DHCP)", "Provided by your network (DHCP)", "由您的网络提供 (DHCP)", "Предоставляется вашей сетью (DHCP)", "Fornito dalla tua rete (DHCP)", "Proporcionado por tu red (DHCP)", "Fornecido pela sua rede (DHCP)", "Von Ihrem Netzwerk bereitgestellt (DHCP)"],
    IncludeIpv6 => ["Inclure IPv6", "Include IPv6", "包含 IPv6", "Включить IPv6", "Includi IPv6", "Incluir IPv6", "Incluir IPv6", "IPv6 einbeziehen"],
    Providers => ["Fournisseurs", "Providers", "服务商", "Провайдеры", "Provider", "Proveedores", "Provedores", "Anbieter"],
    All => ["Tous", "All", "全部", "Все", "Tutti", "Todos", "Todos", "Alle"],
    KindOpen => ["Sans filtrage", "Unfiltered", "无过滤", "Без фильтрации", "Senza filtri", "Sin filtrado", "Sem filtragem", "Ungefiltert"],
    KindProtection => ["Protection", "Protection", "防护", "Защита", "Protezione", "Protección", "Proteção", "Schutz"],
    KindFamily => ["Famille", "Family", "家庭", "Семья", "Famiglia", "Familia", "Família", "Familie"],
    Apply => ["Appliquer", "Apply", "应用", "Применить", "Applica", "Aplicar", "Aplicar", "Anwenden"],
    Revert => ["Revenir au DNS par défaut", "Revert to default DNS", "恢复默认 DNS", "Вернуть DNS по умолчанию", "Ripristina il DNS predefinito", "Volver al DNS predeterminado", "Voltar ao DNS padrão", "Zurück zum Standard-DNS"],
    // ---- Noms de variantes
    NameStandard => ["Standard", "Standard", "标准", "Стандартный", "Standard", "Estándar", "Padrão", "Standard"],
    NameSecurity => ["Sécurité", "Security", "安全", "Безопасность", "Sicurezza", "Seguridad", "Segurança", "Sicherheit"],
    NameFamily => ["Famille", "Family", "家庭", "Семейный", "Famiglia", "Familia", "Família", "Familie"],
    NameRecommended => ["Recommandé", "Recommended", "推荐", "Рекомендуемый", "Consigliato", "Recomendado", "Recomendado", "Empfohlen"],
    NameNoBlocking => ["Sans blocage", "No blocking", "不拦截", "Без блокировки", "Senza blocco", "Sin bloqueo", "Sem bloqueio", "Ohne Blockierung"],
    NameWithEcs => ["Avec ECS", "With ECS", "带 ECS", "С ECS", "Con ECS", "Con ECS", "Com ECS", "Mit ECS"],
    NameDefault => ["Par défaut", "Default", "默认", "По умолчанию", "Predefinito", "Predeterminado", "Padrão", "Standardmäßig"],
    // ---- Descriptions de variantes
    DescNoFilter => ["Sans filtrage", "No filtering", "无过滤", "Без фильтрации", "Nessun filtro", "Sin filtrado", "Sem filtragem", "Keine Filterung"],
    DescMalware => ["Bloque les malwares", "Blocks malware", "拦截恶意软件", "Блокирует вредоносное ПО", "Blocca i malware", "Bloquea malware", "Bloqueia malware", "Blockiert Malware"],
    DescMalwareAdult => ["Bloque malwares et contenu adulte", "Blocks malware and adult content", "拦截恶意软件和成人内容", "Блокирует вредоносное ПО и контент для взрослых", "Blocca malware e contenuti per adulti", "Bloquea malware y contenido para adultos", "Bloqueia malware e conteúdo adulto", "Blockiert Malware und Inhalte für Erwachsene"],
    DescMalwareDnssec => ["Blocage des malwares, DNSSEC", "Malware blocking, DNSSEC", "拦截恶意软件，DNSSEC", "Блокировка вредоносного ПО, DNSSEC", "Blocco dei malware, DNSSEC", "Bloqueo de malware, DNSSEC", "Bloqueio de malware, DNSSEC", "Malware-Blockierung, DNSSEC"],
    DescDnssec => ["Sans filtrage, DNSSEC", "No filtering, DNSSEC", "无过滤，DNSSEC", "Без фильтрации, DNSSEC", "Nessun filtro, DNSSEC", "Sin filtrado, DNSSEC", "Sem filtragem, DNSSEC", "Keine Filterung, DNSSEC"],
    DescEcs => ["Blocage + EDNS Client Subnet (CDN)", "Blocking + EDNS Client Subnet (CDN)", "拦截 + EDNS 客户端子网 (CDN)", "Блокировка + EDNS Client Subnet (CDN)", "Blocco + EDNS Client Subnet (CDN)", "Bloqueo + EDNS Client Subnet (CDN)", "Bloqueio + EDNS Client Subnet (CDN)", "Blockierung + EDNS Client Subnet (CDN)"],
    DescAds => ["Bloque pubs, traqueurs et phishing", "Blocks ads, trackers and phishing", "拦截广告、跟踪器和网络钓鱼", "Блокирует рекламу, трекеры и фишинг", "Blocca pubblicità, tracker e phishing", "Bloquea anuncios, rastreadores y phishing", "Bloqueia anúncios, rastreadores e phishing", "Blockiert Werbung, Tracker und Phishing"],
    DescNoBlock => ["Aucun blocage", "Nothing blocked", "不拦截任何内容", "Ничего не блокируется", "Nessun blocco", "Sin bloqueos", "Sem bloqueios", "Keine Blockierung"],
    DescAdsAdult => ["Par défaut + contenu adulte", "Default + adult content", "默认 + 成人内容", "По умолчанию + контент для взрослых", "Predefinito + contenuti per adulti", "Predeterminado + contenido para adultos", "Padrão + conteúdo adulto", "Standard + Inhalte für Erwachsene"],
    DescHome => ["Protection de base (filtres personnalisables avec compte)", "Basic protection (customizable filters with an account)", "基础防护（登录账户后可自定义过滤）", "Базовая защита (настраиваемые фильтры с аккаунтом)", "Protezione di base (filtri personalizzabili con account)", "Protección básica (filtros personalizables con cuenta)", "Proteção básica (filtros personalizáveis com conta)", "Basisschutz (anpassbare Filter mit Konto)"],
    DescAdult => ["Bloque le contenu adulte", "Blocks adult content", "拦截成人内容", "Блокирует контент для взрослых", "Blocca i contenuti per adulti", "Bloquea contenido para adultos", "Bloqueia conteúdo adulto", "Blockiert Inhalte für Erwachsene"],
    DescMalwarePhishing => ["Bloque malwares et phishing", "Blocks malware and phishing", "拦截恶意软件和网络钓鱼", "Блокирует вредоносное ПО и фишинг", "Blocca malware e phishing", "Bloquea malware y phishing", "Bloqueia malware e phishing", "Blockiert Malware und Phishing"],
    DescAdultThreats => ["Bloque contenu adulte et menaces", "Blocks adult content and threats", "拦截成人内容和威胁", "Блокирует контент для взрослых и угрозы", "Blocca contenuti per adulti e minacce", "Bloquea contenido para adultos y amenazas", "Bloqueia conteúdo adulto e ameaças", "Blockiert Inhalte für Erwachsene und Bedrohungen"],
    DescStrongFilter => ["Filtre renforcé + SafeSearch", "Strict filter + SafeSearch", "严格过滤 + SafeSearch", "Строгий фильтр + SafeSearch", "Filtro rigoroso + SafeSearch", "Filtro estricto + SafeSearch", "Filtro rigoroso + SafeSearch", "Strenger Filter + SafeSearch"],
    DescProtectionAdult => ["Protection + contenu adulte", "Protection + adult content", "防护 + 成人内容", "Защита + контент для взрослых", "Protezione + contenuti per adulti", "Protección + contenido para adultos", "Proteção + conteúdo adulto", "Schutz + Inhalte für Erwachsene"],
    DescDangerousSites => ["Protection contre les sites dangereux", "Protection against dangerous sites", "防范危险网站", "Защита от опасных сайтов", "Protezione dai siti pericolosi", "Protección contra sitios peligrosos", "Proteção contra sites perigosos", "Schutz vor gefährlichen Websites"],
    DescFamilyFilter => ["Filtrage familial", "Family filtering", "家庭过滤", "Семейная фильтрация", "Filtro famiglia", "Filtrado familiar", "Filtragem familiar", "Familienfilter"],
    DescSingleServer => ["Sans filtrage (un seul serveur)", "No filtering (single server)", "无过滤（仅一个服务器）", "Без фильтрации (один сервер)", "Nessun filtro (un solo server)", "Sin filtrado (un solo servidor)", "Sem filtragem (um só servidor)", "Keine Filterung (nur ein Server)"],
    DescSecurityFilter => ["Filtrage de sécurité", "Security filtering", "安全过滤", "Фильтрация безопасности", "Filtro di sicurezza", "Filtrado de seguridad", "Filtragem de segurança", "Sicherheitsfilter"],
    // ---- Slogans des fournisseurs
    TagCloudflare => ["Rapide et respectueux de la vie privée", "Fast and privacy-friendly", "快速且注重隐私", "Быстрый и бережно относится к приватности", "Veloce e rispettoso della privacy", "Rápido y respetuoso con la privacidad", "Rápido e respeitador da privacidade", "Schnell und datenschutzfreundlich"],
    TagGoogle => ["DNS public, fiable et universel", "Public DNS, reliable and universal", "公共 DNS，可靠且通用", "Публичный DNS, надёжный и универсальный", "DNS pubblico, affidabile e universale", "DNS público, fiable y universal", "DNS público, confiável e universal", "Öffentliches DNS, zuverlässig und universell"],
    TagQuad9 => ["Bloque les domaines malveillants", "Blocks malicious domains", "拦截恶意域名", "Блокирует вредоносные домены", "Blocca i domini dannosi", "Bloquea dominios maliciosos", "Bloqueia domínios maliciosos", "Blockiert schädliche Domains"],
    TagAdguard => ["Bloque publicités et traqueurs", "Blocks ads and trackers", "拦截广告和跟踪器", "Блокирует рекламу и трекеры", "Blocca pubblicità e tracker", "Bloquea anuncios y rastreadores", "Bloqueia anúncios e rastreadores", "Blockiert Werbung und Tracker"],
    TagOpendns => ["Cisco, filtrage de sécurité", "Cisco, security filtering", "思科，安全过滤", "Cisco, фильтрация безопасности", "Cisco, filtro di sicurezza", "Cisco, filtrado de seguridad", "Cisco, filtragem de segurança", "Cisco, Sicherheitsfilter"],
    TagCleanbrowsing => ["Filtrage famille et sécurité", "Family and security filtering", "家庭与安全过滤", "Семейная фильтрация и безопасность", "Filtro famiglia e sicurezza", "Filtrado familiar y de seguridad", "Filtragem familiar e de segurança", "Familien- und Sicherheitsfilter"],
    TagCira => ["Résolveur canadien à but non lucratif", "Canadian non-profit resolver", "加拿大非营利解析服务", "Канадский некоммерческий резолвер", "Resolver canadese senza scopo di lucro", "Resolutor canadiense sin ánimo de lucro", "Resolvedor canadense sem fins lucrativos", "Kanadischer gemeinnütziger Resolver"],
    TagYandex => ["Résolveur de Yandex", "Yandex resolver", "Yandex 解析服务", "Резолвер Яндекса", "Resolver di Yandex", "Resolutor de Yandex", "Resolvedor da Yandex", "Yandex-Resolver"],
    TagControld => ["Résolveur non filtrant", "Non-filtering resolver", "无过滤解析服务", "Резолвер без фильтрации", "Resolver senza filtri", "Resolutor sin filtrado", "Resolvedor sem filtragem", "Resolver ohne Filter"],
    TagDnssb => ["Résolveur public indépendant", "Independent public resolver", "独立公共解析服务", "Независимый публичный резолвер", "Resolver pubblico indipendente", "Resolutor público independiente", "Resolvedor público independente", "Unabhängiger öffentlicher Resolver"],
    TagDnswatch => ["Sans journalisation, sans filtrage", "No logging, no filtering", "无日志，无过滤", "Без журналов и фильтрации", "Nessun log, nessun filtro", "Sin registros, sin filtrado", "Sem registos, sem filtragem", "Keine Protokollierung, keine Filterung"],
    TagHe => ["Résolveur de l'opérateur HE.net", "Resolver of the HE.net operator", "HE.net 运营商的解析服务", "Резолвер оператора HE.net", "Resolver dell'operatore HE.net", "Resolutor del operador HE.net", "Resolvedor do operador HE.net", "Resolver des Betreibers HE.net"],
    TagComodo => ["Secure DNS (usage personnel)", "Secure DNS (personal use)", "Secure DNS（个人使用）", "Secure DNS (для личного использования)", "Secure DNS (uso personale)", "Secure DNS (uso personal)", "Secure DNS (uso pessoal)", "Secure DNS (private Nutzung)"],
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
        assert_eq!(Lang::from_locale("ja-JP"), None);
    }
}
