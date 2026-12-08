// SPDX-License-Identifier: GPL-2.0-or-later
// Übersetzt aus OpenSoar/XCSoar (Copyright The XCSoar Project)

//! Language/Table.cpp: Tabelle der eingebauten Sprachen. Übernommen sind die Spalten, die auf Linux
//! (USE_LIBINTL: Locale, Ressource, Name) und Android/Mac (HAVE_BUILTIN_LANGUAGES: Ressource, Name) gelten;
//! die eingebetteten `.mo`-Daten (begin/size) und die Windows-Sprachnummer gehören zur Plattform und
//! werden nicht übersetzt. Locale steht nur auf Linux im Original.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuiltinLanguage {
    pub locale: &'static str,
    pub resource: &'static str,
    pub name: &'static str,
}

pub const LANGUAGE_TABLE: [BuiltinLanguage; 33] = [
    BuiltinLanguage { locale: "bg_BG.UTF-8", resource: "bg.mo", name: "Bulgarian" },
    BuiltinLanguage { locale: "ca_ES.UTF-8", resource: "ca.mo", name: "Catalan" },
    BuiltinLanguage { locale: "zh_CN.UTF-8", resource: "zh_CN.mo", name: "Simplified Chinese" },
    BuiltinLanguage { locale: "zh_HK.UTF-8", resource: "zh_Hant.mo", name: "Traditional Chinese" },
    BuiltinLanguage { locale: "cs_CZ.UTF-8", resource: "cs.mo", name: "Czech" },
    BuiltinLanguage { locale: "da_DK.UTF-8", resource: "da.mo", name: "Danish" },
    BuiltinLanguage { locale: "de_DE.UTF-8", resource: "de.mo", name: "German" },
    BuiltinLanguage { locale: "el_GR.UTF-8", resource: "el.mo", name: "Greek" },
    BuiltinLanguage { locale: "es_ES.UTF-8", resource: "es.mo", name: "Spanish" },
    BuiltinLanguage { locale: "fi_FI.UTF-8", resource: "fi.mo", name: "Finnish" },
    BuiltinLanguage { locale: "fr_FR.UTF-8", resource: "fr.mo", name: "French" },
    BuiltinLanguage { locale: "he_IL.UTF-8", resource: "he.mo", name: "Hebrew" },
    BuiltinLanguage { locale: "hr_HR.UTF-8", resource: "hr.mo", name: "Croatian" },
    BuiltinLanguage { locale: "hu_HU.UTF-8", resource: "hu.mo", name: "Hungarian" },
    BuiltinLanguage { locale: "it_IT.UTF-8", resource: "it.mo", name: "Italian" },
    BuiltinLanguage { locale: "ja_HP.UTF-8", resource: "ja.mo", name: "Japanese" },
    BuiltinLanguage { locale: "ko_KR.UTF-8", resource: "ko.mo", name: "Korean" },
    BuiltinLanguage { locale: "lt_LT.UTF-8", resource: "lt.mo", name: "Lithuanian" },
    BuiltinLanguage { locale: "nb_NO.UTF-8", resource: "nb.mo", name: "Norwegian" },
    BuiltinLanguage { locale: "nl_NL.UTF-8", resource: "nl.mo", name: "Dutch" },
    BuiltinLanguage { locale: "pl_PL.UTF-8", resource: "pl.mo", name: "Polish" },
    BuiltinLanguage { locale: "pt_BR.UTF-8", resource: "pt_BR.mo", name: "Brazilian Portuguese" },
    BuiltinLanguage { locale: "pt_PT.UTF-8", resource: "pt.mo", name: "Portuguese" },
    BuiltinLanguage { locale: "ro_RO.UTF-8", resource: "ro.mo", name: "Romanian" },
    BuiltinLanguage { locale: "ru_RU.UTF-8", resource: "ru.mo", name: "Russian" },
    BuiltinLanguage { locale: "sk_SK.UTF-8", resource: "sk.mo", name: "Slovak" },
    BuiltinLanguage { locale: "sl_SI.UTF-8", resource: "sl.mo", name: "Slovenian" },
    BuiltinLanguage { locale: "sr_RS.UTF-8", resource: "sr.mo", name: "Serbian" },
    BuiltinLanguage { locale: "sv_SE.UTF-8", resource: "sv.mo", name: "Swedish" },
    BuiltinLanguage { locale: "te_IN.UTF-8", resource: "te.mo", name: "Telugu" },
    BuiltinLanguage { locale: "tr_TR.UTF-8", resource: "tr.mo", name: "Turkish" },
    BuiltinLanguage { locale: "uk_UA.UTF-8", resource: "uk.mo", name: "Ukranian" },
    BuiltinLanguage { locale: "vi_VN.UTF-8", resource: "vi.mo", name: "Vietnamese" },
];
