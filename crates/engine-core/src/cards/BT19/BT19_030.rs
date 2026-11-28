//! BT19-030 Renamon（レナモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 / Rookie / Data / [Beastkin].
//! Digivolve: Yellow 0 from Lv.2.
//! [Effect] [Start of Your Main Phase] If you have [Rika Nonaka] or [Calumon], gain 1 memory.
//! [Inherited] [Your Turn] [Once Per Turn] When you use Option cards with a use cost of 2 or more, 1
//!   of your opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//! Q&A: Q5459 — the "when you use an Option" trigger activates AFTER the used Option's [Main] resolves.
//!   Q5460 — only on an actual USE (a [Security]-effect / not-used activation doesn't count). Q5462 —
//!   the "cost of 2 or more" reads the current use cost at declaration, so a card whose pay-cost is reduced to ≤1
//!   still triggers; Q5463 — a free use of an originally-≥2 Option still triggers.
//!
//! - effect[0] `[Start of Your Main Phase]`: gain 1 memory if you have a [Rika Nonaka] or [Calumon]
//!   card in play (§4-10 in-play — any card-type top whose name contains either). NOT OPT.
//! - inherited `[Your Turn][Once Per Turn]` (`When::WhenOptionUsed`, BT17-031 shape): when YOU use an
//!   Option with a PRINTED use cost ≥2, 1 opponent Digimon gets -2000 DP for the turn
//!   (`Op::ModifyDp { duration: ThisTurn }`). The body is exposed (`pub`) — the BT19 Tamers-deck line
//!   (BT19-034 Kyubimon / BT19-040 Sakuyamon / BT19-083 Rika Nonaka) prints it identically.

use crate::card_query::catalog::bt19_030 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_030::MINUS_DP_PICK;

/// "[Rika Nonaka] or [Calumon]" — a card of any type whose name contains either (alias-aware).
fn rika_or_calumon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1) || d.matches_name(&query::NAME_EXACT_2)
}

// [Start of Your Main Phase]: gain 1 memory if you have [Rika Nonaka] or [Calumon] in play.
fn start_of_main(ctx: &Ctx) -> RunResult {
    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        rika_or_calumon(d)
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// inherited `[Your Turn][Once Per Turn]` (`When::WhenOptionUsed`): when YOU use an Option with a
/// printed use cost ≥2, 1 opponent Digimon gets -2000 DP for the turn. Shared verbatim by the BT19
/// Tamers-deck line (BT19-034/040/083 print the same box).
pub fn inherited_option_used_minus2000(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::OptionUsed { player, facts, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing); // "when YOU use"
    }
    // Q5462/Q5463: read the used card's ORIGINAL/printed use cost, not the reduced pay amount.
    if !facts.use_cost().at_least(2) {
        return Ok(Outcome::Nothing);
    }
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS_DP_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-030",
    name: "レナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When you use Option cards with a use cost of 2 or more, 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【自分のターン】[ターンに1回]自分が使用コスト2以上のオプションカードを使用したとき、ターン終了まで、相手のデジモン1体をDP-2000。",
                "【我方回合】［每回合1次］我方使用消耗值2以上的行動卡時，在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【我方的回合】[每回合1次]当我方使用费用为2或更高的选项卡牌时，直到回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you have [Rika Nonaka] or [Calumon], gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の「牧野留姫」/「クルモン」がいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在我方「牧野留姫」/「古樂獸」，記憶體+1。",
                "【我方的主要阶段开始时】若我方的场上存在“牧野留姫”/“古乐兽”，则内存值+1。",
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
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::new(
            When::WhenOptionUsed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_option_used_minus2000(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static RIKA: CardDef = CardDef {
        number: "T-RIKA",
        name: "牧野留姫",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A yellow Lv.4 host so Renamon's inherited box is BURIED/live + it meets the Yellow Option's
    // §4-22 colour requirement.
    static KYUBI: CardDef = CardDef {
        number: "T-KYU",
        name: "キュウビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A cost-2 Option ([Main] draws 1) — the inherited-box trigger source.
    static OPT2: CardDef = CardDef {
        number: "T-OPT2",
        name: "Bigopt",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A cost-1 Option — below the ≥2 threshold; must NOT trigger.
    static OPT1: CardDef = CardDef {
        number: "T-OPT1",
        name: "Smallopt",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    // [Start of Your Main Phase]: with a [Rika Nonaka] in play, gain 1 memory.
    #[test]
    fn start_of_main_gains_memory_with_rika() {
        let reg = Registry::new(vec![&CARD, &RIKA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing → Main fires the trigger
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-030"]));
        g.players[0].battle.push(inst(2, &["T-RIKA"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 1, "gained 1 memory (Rika in play)");
    }

    // [Start of Your Main Phase]: without [Rika Nonaka]/[Calumon], no memory gain.
    #[test]
    fn start_of_main_no_memory_without_rika_or_calumon() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-030"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 0, "no Rika/Calumon → no memory");
    }

    // inherited [Your Turn][OPT]: using a cost-2 Option gives 1 opp Digimon -2000 DP.
    #[test]
    fn inherited_minus2000_on_cost2_option() {
        let reg = Registry::new(vec![&CARD, &OPT2, &OPP, &KYUBI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        // Renamon buried under a yellow Digimon so its inherited box is live.
        g.players[0].battle.push(inst(1, &["BT19-030", "T-KYU"]));
        g.players[0].hand = vec!["T-OPT2".into()];
        g.players[0].deck = vec!["T-KYU".into(); 3];
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 9),
            5000 - 2000,
            "opp Digimon -2000 for the turn"
        );
    }

    // inherited box does NOT fire for a cost-1 Option (below the ≥2 threshold).
    #[test]
    fn inherited_no_fire_below_cost2() {
        let reg = Registry::new(vec![&CARD, &OPT1, &OPP, &KYUBI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-030", "T-KYU"]));
        g.players[0].hand = vec!["T-OPT1".into()];
        g.players[0].deck = vec!["T-KYU".into(); 3];
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 9),
            5000,
            "no -2000 for a cost-1 Option"
        );
    }
}
