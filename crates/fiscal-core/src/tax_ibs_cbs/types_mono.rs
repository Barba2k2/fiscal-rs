//! Monofásico (combustíveis) data types — NT 2025.002-RTC v1.60 (UB84–UB105b).

use serde::{Deserialize, Serialize};

// ── IBS Monofásico Ad Rem (UB85a–UB89b) ─────────────────────────────────

/// IBS monofásico ad rem padrão: `<gIBSMonoAdRem>/<gMonoPadrao>` (UB86).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GIbsMonoAdRemPadraoData {
    /// Quantidade tributada na monofasia (`qBCMono`).
    pub q_bc_mono: String,
    /// Alíquota ad rem do IBS (`adRemIBS`).
    pub ad_rem_ibs: String,
    /// Valor do IBS monofásico (`vIBSMono`).
    pub v_ibs_mono: String,
}

impl GIbsMonoAdRemPadraoData {
    /// Create a new `GIbsMonoAdRemPadraoData`.
    pub fn new(
        q_bc_mono: impl Into<String>,
        ad_rem_ibs: impl Into<String>,
        v_ibs_mono: impl Into<String>,
    ) -> Self {
        Self {
            q_bc_mono: q_bc_mono.into(),
            ad_rem_ibs: ad_rem_ibs.into(),
            v_ibs_mono: v_ibs_mono.into(),
        }
    }
}

/// IBS monofásico ad rem retenção: `<gIBSMonoAdRem>/<gMonoReten>` (UB87).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GIbsMonoAdRemRetenData {
    /// Quantidade tributada sujeita à retenção na monofasia (`qBCMonoReten`).
    pub q_bc_mono_reten: String,
    /// Alíquota ad rem do IBS sujeito à retenção (`adRemIBSReten`).
    pub ad_rem_ibs_reten: String,
    /// Valor do IBS monofásico sujeito à retenção (`vIBSMonoReten`).
    pub v_ibs_mono_reten: String,
}

impl GIbsMonoAdRemRetenData {
    /// Create a new `GIbsMonoAdRemRetenData`.
    pub fn new(
        q_bc_mono_reten: impl Into<String>,
        ad_rem_ibs_reten: impl Into<String>,
        v_ibs_mono_reten: impl Into<String>,
    ) -> Self {
        Self {
            q_bc_mono_reten: q_bc_mono_reten.into(),
            ad_rem_ibs_reten: ad_rem_ibs_reten.into(),
            v_ibs_mono_reten: v_ibs_mono_reten.into(),
        }
    }
}

/// IBS monofásico ad rem retido anteriormente: `<gIBSMonoAdRem>/<gMonoRet>` (UB88).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GIbsMonoAdRemRetData {
    /// Valor do IBS retido anteriormente (`vIBSMonoRet`).
    pub v_ibs_mono_ret: String,
}

impl GIbsMonoAdRemRetData {
    /// Create a new `GIbsMonoAdRemRetData`.
    pub fn new(v_ibs_mono_ret: impl Into<String>) -> Self {
        Self {
            v_ibs_mono_ret: v_ibs_mono_ret.into(),
        }
    }
}

/// IBS monofásico ad rem diferença de pBio: `<gIBSMonoAdRem>/<gpBioDiferenca>` (UB89).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GIbsMonoAdRemPBioDiferencaData {
    /// Quantidade de Biocombustível (EAC) a recolher ou ressarcir (`qBCBioComb`).
    pub q_bc_bio_comb: String,
    /// Valor do IBS correspondente à diferença em relação ao pBioObrigatório (`vIBSDiferenca`).
    pub v_ibs_diferenca: String,
}

impl GIbsMonoAdRemPBioDiferencaData {
    /// Create a new `GIbsMonoAdRemPBioDiferencaData`.
    pub fn new(q_bc_bio_comb: impl Into<String>, v_ibs_diferenca: impl Into<String>) -> Self {
        Self {
            q_bc_bio_comb: q_bc_bio_comb.into(),
            v_ibs_diferenca: v_ibs_diferenca.into(),
        }
    }
}

/// Grupo de tributação monofásica ad rem do IBS: `<gIBSMonoAdRem>` (UB85a).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GIbsMonoAdRemData {
    /// Tributação monofásica padrão (`gMonoPadrao`). Optional.
    pub g_mono_padrao: Option<GIbsMonoAdRemPadraoData>,
    /// Tributação monofásica sujeita à retenção (`gMonoReten`). Optional.
    pub g_mono_reten: Option<GIbsMonoAdRemRetenData>,
    /// Tributação monofásica retida anteriormente (`gMonoRet`). Optional.
    pub g_mono_ret: Option<GIbsMonoAdRemRetData>,
    /// Diferença de mistura de biocombustível (`gpBioDiferenca`). Optional.
    pub gp_bio_diferenca: Option<GIbsMonoAdRemPBioDiferencaData>,
}

impl GIbsMonoAdRemData {
    /// Create a new `GIbsMonoAdRemData`.
    pub fn new() -> Self {
        Self::default()
    }
    /// Set `gMonoPadrao`.
    pub fn g_mono_padrao(mut self, v: GIbsMonoAdRemPadraoData) -> Self {
        self.g_mono_padrao = Some(v);
        self
    }
    /// Set `gMonoReten`.
    pub fn g_mono_reten(mut self, v: GIbsMonoAdRemRetenData) -> Self {
        self.g_mono_reten = Some(v);
        self
    }
    /// Set `gMonoRet`.
    pub fn g_mono_ret(mut self, v: GIbsMonoAdRemRetData) -> Self {
        self.g_mono_ret = Some(v);
        self
    }
    /// Set `gpBioDiferenca`.
    pub fn gp_bio_diferenca(mut self, v: GIbsMonoAdRemPBioDiferencaData) -> Self {
        self.gp_bio_diferenca = Some(v);
        self
    }
}

// ── IBS Monofásico Ad Valorem (UB90–UB94b) ──────────────────────────────

/// IBS monofásico ad valorem padrão: `<gIBSMonoAdValorem>/<gMonoPadrao>` (UB91).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GIbsMonoAdValoremPadraoData {
    /// Valor tributado na monofasia (`vBCMono`).
    pub v_bc_mono: String,
    /// Alíquota ad valorem do IBS Estadual (`pAliqMonoUF`).
    pub p_aliq_mono_uf: String,
    /// Valor do IBS monofásico Estadual (`vIBSMonoUF`).
    pub v_ibs_mono_uf: String,
    /// Alíquota ad valorem do IBS Municipal (`pAliqMonoMun`).
    pub p_aliq_mono_mun: String,
    /// Valor do IBS monofásico Municipal (`vIBSMonoMun`).
    pub v_ibs_mono_mun: String,
    /// Valor do IBS monofásico (`vIBSMono`).
    pub v_ibs_mono: String,
}

impl GIbsMonoAdValoremPadraoData {
    /// Create a new `GIbsMonoAdValoremPadraoData`.
    pub fn new(
        v_bc_mono: impl Into<String>,
        p_aliq_mono_uf: impl Into<String>,
        v_ibs_mono_uf: impl Into<String>,
        p_aliq_mono_mun: impl Into<String>,
        v_ibs_mono_mun: impl Into<String>,
        v_ibs_mono: impl Into<String>,
    ) -> Self {
        Self {
            v_bc_mono: v_bc_mono.into(),
            p_aliq_mono_uf: p_aliq_mono_uf.into(),
            v_ibs_mono_uf: v_ibs_mono_uf.into(),
            p_aliq_mono_mun: p_aliq_mono_mun.into(),
            v_ibs_mono_mun: v_ibs_mono_mun.into(),
            v_ibs_mono: v_ibs_mono.into(),
        }
    }
}

/// IBS monofásico ad valorem retenção: `<gIBSMonoAdValorem>/<gMonoReten>` (UB92).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GIbsMonoAdValoremRetenData {
    /// Valor tributado sujeito à retenção na monofasia (`vBCMonoReten`).
    pub v_bc_mono_reten: String,
    /// Alíquota ad valorem do IBS sujeito à retenção (`pAliqMonoReten`).
    pub p_aliq_mono_reten: String,
    /// Valor do IBS monofásico sujeito à retenção (`vIBSMonoReten`).
    pub v_ibs_mono_reten: String,
}

impl GIbsMonoAdValoremRetenData {
    /// Create a new `GIbsMonoAdValoremRetenData`.
    pub fn new(
        v_bc_mono_reten: impl Into<String>,
        p_aliq_mono_reten: impl Into<String>,
        v_ibs_mono_reten: impl Into<String>,
    ) -> Self {
        Self {
            v_bc_mono_reten: v_bc_mono_reten.into(),
            p_aliq_mono_reten: p_aliq_mono_reten.into(),
            v_ibs_mono_reten: v_ibs_mono_reten.into(),
        }
    }
}

/// IBS monofásico ad valorem retido anteriormente: `<gIBSMonoAdValorem>/<gMonoRet>` (UB93).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GIbsMonoAdValoremRetData {
    /// Valor do IBS retido anteriormente (`vIBSMonoRet`).
    pub v_ibs_mono_ret: String,
}

impl GIbsMonoAdValoremRetData {
    /// Create a new `GIbsMonoAdValoremRetData`.
    pub fn new(v_ibs_mono_ret: impl Into<String>) -> Self {
        Self {
            v_ibs_mono_ret: v_ibs_mono_ret.into(),
        }
    }
}

/// IBS monofásico ad valorem diferença de pBio: `<gIBSMonoAdValorem>/<gpBioDiferenca>` (UB94).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GIbsMonoAdValoremPBioDiferencaData {
    /// Quantidade de Biocombustível (EAC) a recolher ou ressarcir (`qBCBioComb`).
    pub q_bc_bio_comb: String,
    /// Valor do IBS correspondente à diferença em relação ao pBioObrigatório (`vIBSDiferenca`).
    pub v_ibs_diferenca: String,
}

impl GIbsMonoAdValoremPBioDiferencaData {
    /// Create a new `GIbsMonoAdValoremPBioDiferencaData`.
    pub fn new(q_bc_bio_comb: impl Into<String>, v_ibs_diferenca: impl Into<String>) -> Self {
        Self {
            q_bc_bio_comb: q_bc_bio_comb.into(),
            v_ibs_diferenca: v_ibs_diferenca.into(),
        }
    }
}

/// Grupo de tributação monofásica ad valorem do IBS: `<gIBSMonoAdValorem>` (UB90).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GIbsMonoAdValoremData {
    /// Tributação monofásica padrão (`gMonoPadrao`). Optional.
    pub g_mono_padrao: Option<GIbsMonoAdValoremPadraoData>,
    /// Tributação monofásica sujeita à retenção (`gMonoReten`). Optional.
    pub g_mono_reten: Option<GIbsMonoAdValoremRetenData>,
    /// Tributação monofásica retida anteriormente (`gMonoRet`). Optional.
    pub g_mono_ret: Option<GIbsMonoAdValoremRetData>,
    /// Diferença de mistura de biocombustível (`gpBioDiferenca`). Optional.
    pub gp_bio_diferenca: Option<GIbsMonoAdValoremPBioDiferencaData>,
}

impl GIbsMonoAdValoremData {
    /// Create a new `GIbsMonoAdValoremData`.
    pub fn new() -> Self {
        Self::default()
    }
    /// Set `gMonoPadrao`.
    pub fn g_mono_padrao(mut self, v: GIbsMonoAdValoremPadraoData) -> Self {
        self.g_mono_padrao = Some(v);
        self
    }
    /// Set `gMonoReten`.
    pub fn g_mono_reten(mut self, v: GIbsMonoAdValoremRetenData) -> Self {
        self.g_mono_reten = Some(v);
        self
    }
    /// Set `gMonoRet`.
    pub fn g_mono_ret(mut self, v: GIbsMonoAdValoremRetData) -> Self {
        self.g_mono_ret = Some(v);
        self
    }
    /// Set `gpBioDiferenca`.
    pub fn gp_bio_diferenca(mut self, v: GIbsMonoAdValoremPBioDiferencaData) -> Self {
        self.gp_bio_diferenca = Some(v);
        self
    }
}

// ── CBS Monofásica Ad Rem (UB95a–UB99b) ─────────────────────────────────

/// CBS monofásica ad rem padrão: `<gCBSMonoAdRem>/<gMonoPadrao>` (UB96).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GCbsMonoAdRemPadraoData {
    /// Quantidade tributada na monofasia (`qBCMono`).
    pub q_bc_mono: String,
    /// Alíquota ad rem da CBS (`adRemCBS`).
    pub ad_rem_cbs: String,
    /// Valor da CBS monofásica (`vCBSMono`).
    pub v_cbs_mono: String,
}

impl GCbsMonoAdRemPadraoData {
    /// Create a new `GCbsMonoAdRemPadraoData`.
    pub fn new(
        q_bc_mono: impl Into<String>,
        ad_rem_cbs: impl Into<String>,
        v_cbs_mono: impl Into<String>,
    ) -> Self {
        Self {
            q_bc_mono: q_bc_mono.into(),
            ad_rem_cbs: ad_rem_cbs.into(),
            v_cbs_mono: v_cbs_mono.into(),
        }
    }
}

/// CBS monofásica ad rem retenção: `<gCBSMonoAdRem>/<gMonoReten>` (UB97).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GCbsMonoAdRemRetenData {
    /// Quantidade tributada sujeita à retenção na monofasia (`qBCMonoReten`).
    pub q_bc_mono_reten: String,
    /// Alíquota ad rem da CBS sujeita à retenção (`adRemCBSReten`).
    pub ad_rem_cbs_reten: String,
    /// Valor da CBS monofásica sujeita à retenção (`vCBSMonoReten`).
    pub v_cbs_mono_reten: String,
}

impl GCbsMonoAdRemRetenData {
    /// Create a new `GCbsMonoAdRemRetenData`.
    pub fn new(
        q_bc_mono_reten: impl Into<String>,
        ad_rem_cbs_reten: impl Into<String>,
        v_cbs_mono_reten: impl Into<String>,
    ) -> Self {
        Self {
            q_bc_mono_reten: q_bc_mono_reten.into(),
            ad_rem_cbs_reten: ad_rem_cbs_reten.into(),
            v_cbs_mono_reten: v_cbs_mono_reten.into(),
        }
    }
}

/// CBS monofásica ad rem retida anteriormente: `<gCBSMonoAdRem>/<gMonoRet>` (UB98).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GCbsMonoAdRemRetData {
    /// Valor da CBS retida anteriormente (`vCBSMonoRet`).
    pub v_cbs_mono_ret: String,
}

impl GCbsMonoAdRemRetData {
    /// Create a new `GCbsMonoAdRemRetData`.
    pub fn new(v_cbs_mono_ret: impl Into<String>) -> Self {
        Self {
            v_cbs_mono_ret: v_cbs_mono_ret.into(),
        }
    }
}

/// CBS monofásica ad rem diferença de pBio: `<gCBSMonoAdRem>/<gpBioDiferenca>` (UB99).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GCbsMonoAdRemPBioDiferencaData {
    /// Quantidade de Biocombustível (EAC) a recolher ou ressarcir (`qBCBioComb`).
    pub q_bc_bio_comb: String,
    /// Valor da CBS correspondente à diferença em relação ao pBioObrigatório (`vCBSDiferenca`).
    pub v_cbs_diferenca: String,
}

impl GCbsMonoAdRemPBioDiferencaData {
    /// Create a new `GCbsMonoAdRemPBioDiferencaData`.
    pub fn new(q_bc_bio_comb: impl Into<String>, v_cbs_diferenca: impl Into<String>) -> Self {
        Self {
            q_bc_bio_comb: q_bc_bio_comb.into(),
            v_cbs_diferenca: v_cbs_diferenca.into(),
        }
    }
}

/// Grupo de tributação monofásica ad rem da CBS: `<gCBSMonoAdRem>` (UB95a).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GCbsMonoAdRemData {
    /// Tributação monofásica padrão (`gMonoPadrao`). Optional.
    pub g_mono_padrao: Option<GCbsMonoAdRemPadraoData>,
    /// Tributação monofásica sujeita à retenção (`gMonoReten`). Optional.
    pub g_mono_reten: Option<GCbsMonoAdRemRetenData>,
    /// Tributação monofásica retida anteriormente (`gMonoRet`). Optional.
    pub g_mono_ret: Option<GCbsMonoAdRemRetData>,
    /// Diferença de mistura de biocombustível (`gpBioDiferenca`). Optional.
    pub gp_bio_diferenca: Option<GCbsMonoAdRemPBioDiferencaData>,
}

impl GCbsMonoAdRemData {
    /// Create a new `GCbsMonoAdRemData`.
    pub fn new() -> Self {
        Self::default()
    }
    /// Set `gMonoPadrao`.
    pub fn g_mono_padrao(mut self, v: GCbsMonoAdRemPadraoData) -> Self {
        self.g_mono_padrao = Some(v);
        self
    }
    /// Set `gMonoReten`.
    pub fn g_mono_reten(mut self, v: GCbsMonoAdRemRetenData) -> Self {
        self.g_mono_reten = Some(v);
        self
    }
    /// Set `gMonoRet`.
    pub fn g_mono_ret(mut self, v: GCbsMonoAdRemRetData) -> Self {
        self.g_mono_ret = Some(v);
        self
    }
    /// Set `gpBioDiferenca`.
    pub fn gp_bio_diferenca(mut self, v: GCbsMonoAdRemPBioDiferencaData) -> Self {
        self.gp_bio_diferenca = Some(v);
        self
    }
}

// ── CBS Monofásica Ad Valorem (UB100–UB104b) ────────────────────────────

/// CBS monofásica ad valorem padrão: `<gCBSMonoAdValorem>/<gMonoPadrao>` (UB101).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GCbsMonoAdValoremPadraoData {
    /// Valor tributado na monofasia (`vBCMono`).
    pub v_bc_mono: String,
    /// Alíquota ad valorem da CBS (`pAliqMonoCBS`).
    pub p_aliq_mono_cbs: String,
    /// Valor da CBS monofásica (`vCBSMono`).
    pub v_cbs_mono: String,
}

impl GCbsMonoAdValoremPadraoData {
    /// Create a new `GCbsMonoAdValoremPadraoData`.
    pub fn new(
        v_bc_mono: impl Into<String>,
        p_aliq_mono_cbs: impl Into<String>,
        v_cbs_mono: impl Into<String>,
    ) -> Self {
        Self {
            v_bc_mono: v_bc_mono.into(),
            p_aliq_mono_cbs: p_aliq_mono_cbs.into(),
            v_cbs_mono: v_cbs_mono.into(),
        }
    }
}

/// CBS monofásica ad valorem retenção: `<gCBSMonoAdValorem>/<gMonoReten>` (UB102).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GCbsMonoAdValoremRetenData {
    /// Valor tributado sujeito à retenção na monofasia (`vBCMonoReten`).
    pub v_bc_mono_reten: String,
    /// Alíquota ad valorem da CBS sujeita à retenção (`pAliqMonoReten`).
    pub p_aliq_mono_reten: String,
    /// Valor da CBS monofásica sujeita à retenção (`vCBSMonoReten`).
    pub v_cbs_mono_reten: String,
}

impl GCbsMonoAdValoremRetenData {
    /// Create a new `GCbsMonoAdValoremRetenData`.
    pub fn new(
        v_bc_mono_reten: impl Into<String>,
        p_aliq_mono_reten: impl Into<String>,
        v_cbs_mono_reten: impl Into<String>,
    ) -> Self {
        Self {
            v_bc_mono_reten: v_bc_mono_reten.into(),
            p_aliq_mono_reten: p_aliq_mono_reten.into(),
            v_cbs_mono_reten: v_cbs_mono_reten.into(),
        }
    }
}

/// CBS monofásica ad valorem retida anteriormente: `<gCBSMonoAdValorem>/<gMonoRet>` (UB103).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GCbsMonoAdValoremRetData {
    /// Valor da CBS retida anteriormente (`vCBSMonoRet`).
    pub v_cbs_mono_ret: String,
}

impl GCbsMonoAdValoremRetData {
    /// Create a new `GCbsMonoAdValoremRetData`.
    pub fn new(v_cbs_mono_ret: impl Into<String>) -> Self {
        Self {
            v_cbs_mono_ret: v_cbs_mono_ret.into(),
        }
    }
}

/// CBS monofásica ad valorem diferença de pBio: `<gCBSMonoAdValorem>/<gpBioDiferenca>` (UB104).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GCbsMonoAdValoremPBioDiferencaData {
    /// Quantidade de Biocombustível (EAC) a recolher ou ressarcir (`qBCBioComb`).
    pub q_bc_bio_comb: String,
    /// Valor da CBS correspondente à diferença em relação ao pBioObrigatório (`vCBSDiferenca`).
    pub v_cbs_diferenca: String,
}

impl GCbsMonoAdValoremPBioDiferencaData {
    /// Create a new `GCbsMonoAdValoremPBioDiferencaData`.
    pub fn new(q_bc_bio_comb: impl Into<String>, v_cbs_diferenca: impl Into<String>) -> Self {
        Self {
            q_bc_bio_comb: q_bc_bio_comb.into(),
            v_cbs_diferenca: v_cbs_diferenca.into(),
        }
    }
}

/// Grupo de tributação monofásica ad valorem da CBS: `<gCBSMonoAdValorem>` (UB100).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GCbsMonoAdValoremData {
    /// Tributação monofásica padrão (`gMonoPadrao`). Optional.
    pub g_mono_padrao: Option<GCbsMonoAdValoremPadraoData>,
    /// Tributação monofásica sujeita à retenção (`gMonoReten`). Optional.
    pub g_mono_reten: Option<GCbsMonoAdValoremRetenData>,
    /// Tributação monofásica retida anteriormente (`gMonoRet`). Optional.
    pub g_mono_ret: Option<GCbsMonoAdValoremRetData>,
    /// Diferença de mistura de biocombustível (`gpBioDiferenca`). Optional.
    pub gp_bio_diferenca: Option<GCbsMonoAdValoremPBioDiferencaData>,
}

impl GCbsMonoAdValoremData {
    /// Create a new `GCbsMonoAdValoremData`.
    pub fn new() -> Self {
        Self::default()
    }
    /// Set `gMonoPadrao`.
    pub fn g_mono_padrao(mut self, v: GCbsMonoAdValoremPadraoData) -> Self {
        self.g_mono_padrao = Some(v);
        self
    }
    /// Set `gMonoReten`.
    pub fn g_mono_reten(mut self, v: GCbsMonoAdValoremRetenData) -> Self {
        self.g_mono_reten = Some(v);
        self
    }
    /// Set `gMonoRet`.
    pub fn g_mono_ret(mut self, v: GCbsMonoAdValoremRetData) -> Self {
        self.g_mono_ret = Some(v);
        self
    }
    /// Set `gpBioDiferenca`.
    pub fn gp_bio_diferenca(mut self, v: GCbsMonoAdValoremPBioDiferencaData) -> Self {
        self.gp_bio_diferenca = Some(v);
        self
    }
}

// ── Grupo Monofásico Completo (UB84) ────────────────────────────────────

/// Grupo monofásico completo: `<gIBSCBSMono>` inside `<IBSCBS>` (UB84).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[cfg_attr(feature = "ts", ts(export))]
#[non_exhaustive]
pub struct GIbsCbsMonoData {
    /// IBS monofásico ad rem (`gIBSMonoAdRem`). Optional.
    pub g_ibs_mono_ad_rem: Option<GIbsMonoAdRemData>,
    /// IBS monofásico ad valorem (`gIBSMonoAdValorem`). Optional.
    pub g_ibs_mono_ad_valorem: Option<GIbsMonoAdValoremData>,
    /// CBS monofásica ad rem (`gCBSMonoAdRem`). Optional.
    pub g_cbs_mono_ad_rem: Option<GCbsMonoAdRemData>,
    /// CBS monofásica ad valorem (`gCBSMonoAdValorem`). Optional.
    pub g_cbs_mono_ad_valorem: Option<GCbsMonoAdValoremData>,
    /// Total IBS monofásico do item (`vTotIBSMonoItem`).
    pub v_tot_ibs_mono_item: String,
    /// Total CBS monofásica do item (`vTotCBSMonoItem`).
    pub v_tot_cbs_mono_item: String,
}

impl GIbsCbsMonoData {
    /// Create a new `GIbsCbsMonoData` with item totals.
    pub fn new(
        v_tot_ibs_mono_item: impl Into<String>,
        v_tot_cbs_mono_item: impl Into<String>,
    ) -> Self {
        Self {
            v_tot_ibs_mono_item: v_tot_ibs_mono_item.into(),
            v_tot_cbs_mono_item: v_tot_cbs_mono_item.into(),
            ..Default::default()
        }
    }
    /// Set `gIBSMonoAdRem`.
    pub fn g_ibs_mono_ad_rem(mut self, v: GIbsMonoAdRemData) -> Self {
        self.g_ibs_mono_ad_rem = Some(v);
        self
    }
    /// Set `gIBSMonoAdValorem`.
    pub fn g_ibs_mono_ad_valorem(mut self, v: GIbsMonoAdValoremData) -> Self {
        self.g_ibs_mono_ad_valorem = Some(v);
        self
    }
    /// Set `gCBSMonoAdRem`.
    pub fn g_cbs_mono_ad_rem(mut self, v: GCbsMonoAdRemData) -> Self {
        self.g_cbs_mono_ad_rem = Some(v);
        self
    }
    /// Set `gCBSMonoAdValorem`.
    pub fn g_cbs_mono_ad_valorem(mut self, v: GCbsMonoAdValoremData) -> Self {
        self.g_cbs_mono_ad_valorem = Some(v);
        self
    }
}
