//! EX7-030 Cendrillmon（サンドリモン） — Yellow Digimon, Lv.6, DP 12000, play cost 12, Mega, Virus,
//!   [Puppet][LIBERATOR].
//! Digivolve: Yellow Lv.5: Cost 4.
//! [Effect]
//!   ＜Overclock ([Puppet] Trait)＞ (At the end of your turn, by deleting 1 of your Tokens or other
//!     [Puppet] trait Digimon, this Digimon attacks a player without suspending.)
//!   [Start of Your Main Phase] [When Digivolving] You may play 1 [Familiar] Token.
//!     ([Familiar] Token: Digimon/Yellow/3000 DP/"[On Deletion] 1 of your opponent's Digimon gets
//!     -3000 DP for the turn.")
//!   [When Attacking] 1 of your opponent's Digimon gets -6000 DP for the turn.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q3847 — attacking via ＜Overclock＞ by deleting a [Familiar] Token fires this card's [When
//!     Attacking] AND the Token's [On Deletion] SIMULTANEOUSLY (§9-1 the active player orders their own
//!     simultaneous triggers). Engine-handled by the shared trigger queue; nothing per-card here.
//!
//! - properties: ＜Overclock ([Puppet])＞ (`Property::Overclock { trait_: "パペット型" }`, §16-34) — the
//!   engine `Sim::overclock_step` handles the end-of-turn deletion-cost attack-without-suspending.
//! - effect[0]/[1] `[Start of Your Main Phase]`+`[When Digivolving]` (shared body): optional — play 1
//!   [Familiar] Token (`Op::CreateToken`, registry key "ST19-Familiar" — reused; each token is "played
//!   by an effect").
//! - effect[2] `[When Attacking]`: 1 opponent Digimon -6000 DP for the turn (`Op::ModifyDp`,
//!   `Duration::ThisTurn`; mandatory if a target).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_030::DEBUFF;
use crate::decision::prompt::catalog::ex7_030::PLAY_FAMILIAR_GATE;

/// `[Start of Your Main Phase]`/`[When Digivolving]`: may play 1 [Familiar] Token.
fn play_familiar(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&PLAY_FAMILIAR_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: "ST19-Familiar".to_string(),
        count: 1,
    }]))
}

/// `[When Attacking]`: 1 opponent Digimon -6000 DP for the turn.
fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -6000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-030",
    name: "サンドリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Overclock {
        trait_: "パペット型",
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] 1 of your opponent's Digimon gets -6000 DP for the turn.",
                "【アタック時】ターン終了まで、相手のデジモン1体をDP-6000。",
                "【攻擊時】在回合結束前，對方1隻數碼寶貝的DP值-6000。",
                "【攻击时】直到回合结束为止，对方1只数码宝贝的DP-6000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [When Digivolving]",
                "【自分のメインフェイズ開始時】【進化時】",
                "【我方主要階段開始時】【進化時】",
                "【我方的主要阶段开始时】【进化时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [When Digivolving] You may play 1 [Familiar] Token. (Digimon/Yellow/3000 DP/\"[On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.\")",
                "【自分のメインフェイズ開始時】【進化時】「使い魔」（デジモン・黄・DP3000・【消滅時】ターン終了まで、相手のデジモン1体をDP-3000。）トークン1体を登場できる。",
                "【我方主要階段開始時】【進化時】1隻「使役魔」（數碼寶貝・黃・DP3000・【消滅時】在回合結束前，對方1隻數碼寶貝的DP值-3000。）的指示物可以登場。",
                "【我方的主要阶段开始时】【进化时】可以登场1只“使魔”（数码宝贝·黄色·DP3000·【消灭时】直到回合结束为止，对方1只数码宝贝的DP-3000。）的替代卡。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_familiar(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_familiar(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The [Familiar] token def (registry key "ST19-Familiar") — mirrors cards/ST19/ST19_Familiar.rs.
    use crate::cards::card_st19_familiar::CARD as FAMILIAR;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(8000), // survives -6000 for the turn (8000-6000=2000 > 0)
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // The yellow Lv.5 base the digivolve line requires.
    static YELLOW5: CardDef = CardDef {
        number: "T-YLW5",
        name: "Yellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    // A low-DP opponent security card so attacking the player resolves cleanly.
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static BLACK5: CardDef = CardDef {
        number: "T-BLK5",
        name: "Black5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    // The file's line was black, and a note beside it recorded that as a deliberate oddity. It was
    // the `_P3` promo face's value. Swap `Color::Yellow` back to `Color::Black` in `digivolve`
    // to fail.
    #[test]
    fn only_a_yellow_lv5_may_digivolve_into_cendrillmon() {
        let reg = Registry::new(vec![&CARD, &YELLOW5, &BLACK5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-YLW5"]));
        g.players[0].battle.push(inst(2, &["T-BLK5"]));
        g.players[0].hand = vec!["EX7-030".into()];
        g.players[0].deck = vec!["T-YLW5".into()]; // §8-1-3 bonus draw source
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "the printed yellow Lv.5 line is a legal source"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "a black Lv.5 is not — black is the _P3 face's colour"
        );
    }

    // [Start of Your Main Phase]: opt in → 1 [Familiar] Token is created.
    #[test]
    fn start_of_main_plays_one_familiar_token() {
        let reg = Registry::new(vec![&CARD, &FAMILIAR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // AdvancePhase → Main fires [Start of Your Main Phase]
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX7-030"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[Answer::Bool(true)]);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST19-Familiar")),
            "1 [Familiar] token was created"
        );
    }

    // Declining the gate → no token.
    #[test]
    fn start_of_main_declining_the_gate_creates_no_token() {
        let reg = Registry::new(vec![&CARD, &FAMILIAR]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX7-030"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[Answer::Bool(false)]);
        let c = e.committed();
        assert_eq!(
            c.players[0].battle.len(),
            1,
            "declined — no [Familiar] token created"
        );
    }

    // [When Digivolving] (the same shared body): opt in → 1 [Familiar] Token is created.
    #[test]
    fn when_digivolving_plays_one_familiar_token() {
        let reg = Registry::new(vec![&CARD, &FAMILIAR, &YELLOW5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10; // above the digivolve cost of 4
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-YLW5"]));
        g.players[0].hand = vec!["EX7-030".into()];
        g.players[0].deck = vec!["T-YLW5".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Bool(true)],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST19-Familiar")),
            "1 [Familiar] token was created"
        );
    }

    // [When Attacking]: 1 opponent Digimon -6000 DP for the turn.
    #[test]
    fn when_attacking_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX7-030"]));
        g.players[1].battle.push(inst(2, &["T-FOE"]));
        g.players[1].security = vec![SecCard::down("T-SEC".into())]; // 12000 DP attacker wins cleanly
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            2000,
            "8000 − 6000 for the turn"
        );
    }
}
