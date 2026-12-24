// core/src/lib.rs
// Cyber-Abhidhamma - Rust Core v2
// Paramattha OS - Rupa 28 + Vithi 15/17

pub mod attention;
pub mod authority;
pub mod citta;
pub mod economy;
pub mod firewall;
pub mod governor;
pub mod interceptor;
pub mod monitor;
pub mod paramattha;
pub mod vattapada;

pub use attention::AttentionLoop;
pub use authority::{Authority, Capability, Ring};
pub use economy::{EconomyEngine, EconomyError, Escrow, LogEntry};
pub use interceptor::{Action, Decision};
pub use vattapada::{Report, Tier, VattaScore, VattapadaEngine, VattapadaError};

// Kamma Impact — ชวนะอกุศลส่งผลต่อ Rupa 4 ธาตุ
pub use paramattha::kamma_impact::{RupaCluster, RupaImpact};
pub use paramattha::mahabhuta::{
    paramattha_execute, ApoDriver, DhammaViolation, Lakkhana, MahabhutaRupa, PathaviDriver,
    TejoDriver, VayoDriver,
};

// Vipaka Loop — รูปที่เสื่อมย้อนกลับมาเป็นปัจจัยให้เกิดอกุศล
pub use paramattha::vipaka_loop::VipakaLoop;

// Vithi 15 - มโนทวารวิถี
pub use paramattha::vithi::{CetasikaVector, CittaJati, InternalCause, Vithi15, JAVANA_COUNT};

// Vithi 17 - ปัญจทวารวิถี (interrupt path)
pub use paramattha::vithi17::{Dvara, GateContext, PdpOutcome, Vithi17};

// VithiMapper — แมปขั้นวิถี → จิต 121 ดวง
pub use paramattha::vithi_mapper::{
    CittaEntry, CittaGroup, CittaStage, MappedMoment, MappedVithi, MapperError, Vipaka,
    VithiMapper, CITTA_TOTAL,
};
