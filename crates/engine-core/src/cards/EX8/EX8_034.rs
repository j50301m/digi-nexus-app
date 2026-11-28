//! EX8-034 Mammothmon（マンモン） — Digimon / Yellow / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Ancient Animal]/[NSo].
//! Digivolve: Yellow Lv.4: Cost 3.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.4 w/[NSo] trait: Cost 3.
//! [Effect]
//!   [When Digivolving] You may play 1 [NSo] trait Digimon card with a play cost of 3 or less from
//!     your hand without paying the cost.
//!   [On Deletion] Give 2 of your opponent's Digimon ＜Security A. -1＞ until the end of their turn.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -4000 DP for the turn.
//! [Security] (none)
//!
//! - digivolve: printed Yellow Lv.4 cost-3 line + the SDC trait line "Lv.4 w/[NSo] trait: Cost 3"
//!   (no colour) — same cost, but distinct eligibility (a non-yellow [NSo] Lv.4 qualifies via the SDC).
//! - effect[0] `[When Digivolving]`: a "you may play 1 …" clause → labeled yes/no gate then a labeled
//!   pick over ≤3-cost [NSo]-trait Digimon in HAND, played free
//!   (`common::play_one_card_from_zones_gated`, which carries the prompts).
//! - effect[1] `[On Deletion]` (self-trigger): give 2 opponent Digimon ＜Security A. -1＞ until the
//!   end of their turn (`Op::GrantKeyword{ Kw::SecurityAttack(-1) }`, `until_their_turn_end`). No
//!   "may": §15-1-5 mandatory, §1-3-2 as many as possible — a labeled pick forced at 2, fewer only
//!   when the opponent has fewer.
//! - inherited `[When Attacking][Once Per Turn]`: 1 opponent Digimon gets -4000 DP this turn
//!   (`Op::ModifyDp`); mandatory, none → skipped.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_034::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex8_034::PLAY_GATE;
use crate::decision::prompt::catalog::ex8_034::SECA_PICK;

/// "1 [NSo] trait Digimon card with a play cost of 3 or less": a Digimon with the [NSo] trait and a
/// printed play cost ≤3.
fn nso_digimon_le3(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_play_cost_at_most(3)
        && crate::card_query::catalog::ex8_034::TRAIT_EXACT_1.matches(&d)
}

/// `[When Digivolving]`: you may play 1 ≤3-cost [NSo] Digimon from hand for free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], nso_digimon_le3, &PLAY_GATE)
}

/// `[On Deletion]`: give 2 opponent Digimon ＜Security A. -1＞ until the end of their turn.
fn on_deletion_seca(ctx: &Ctx) -> RunResult {
    // "Give 2" carries no "may": §15-1-5 mandatory, §1-3-2 as many as possible — forced at 2, fewer
    // only when fewer exist.
    let n = ctx.all_digimons(Filter::opponent_digimon()).len().min(2) as u8;
    let targets = ctx.pick_digimons_prompt(Filter::opponent_digimon(), n, n, &SECA_PICK)?;
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets,
        keyword: Kw::SecurityAttack(-1),
        duration: until_their_turn_end(ctx),
    }]))
}

/// Inherited `[When Attacking][Once Per Turn]`: 1 opponent Digimon gets -4000 DP for the turn.
fn inherited_debuff(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -4000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX8-034",
    name: "マンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[NSo] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["NSo"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT_ANIMAL, crate::TypeTrait::NSO],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-4000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-4000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-4000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 [NSo] trait Digimon card with a play cost of 3 or less from your hand without paying the cost.",
                "【進化時】自分の手札から、特徴に「NSo」を持つ登場コスト3以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方手牌中，1張擁有「NSo」特徵登場消耗值3以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的手牌中，不支付费用登场1张拥有“NSo”特征且登场费用不高于3的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Give 2 of your opponent's Digimon ＜Security A. -1＞ until the end of their turn.",
                "【消滅時】相手のターン終了まで、相手のデジモン2体に≪Sアタック-1≫を与える。",
                "【消滅時】在對方回合結束前，造成對方2隻數碼寶貝《S攻擊-1》。",
                "【消灭时】直到对方的回合结束为止，给与对方的2只数码宝贝《安防攻击-1》效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_seca(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // [NSo]-trait Lv.4 source (also the trait SDC source).
    static NSO4: CardDef = CardDef {
        number: "T-NSO4",
        name: "デビドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    // A ≤3-cost [NSo] Digimon in hand for the free play.
    static NSO_SMALL: CardDef = CardDef {
        number: "T-NSOS",
        name: "ピコデビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };
    static FOE_A: CardDef = CardDef {
        number: "T-FOEA",
        name: "Foemona",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FOE_B: CardDef = CardDef {
        number: "T-FOEB",
        name: "Foemonb",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // A Lv.6 top so Mammothmon (Lv.5) sits under it and its INHERITED [When Attacking] is live.
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "スカルマンモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: opt into the free play of a ≤3-cost [NSo] Digimon from hand.
    #[test]
    fn when_digivolving_plays_nso_free() {
        let reg = Registry::new(vec![&CARD, &NSO4, &NSO_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-NSO4"])); // an NSo Lv.4 source
        g.players[0].hand = vec!["EX8-034".into(), "T-NSOS".into()];
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(|s| s.as_str()) == Some("T-NSOS")),
            "the ≤3-cost [NSo] Digimon entered the battle area"
        );
        // digivolve cost 3 only (the play was free).
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 3,
            "digivolve cost 3; play was free"
        );
    }

    // [On Deletion]: Mammothmon (7000) attacks a suspended 8000, dies ⇒ give 2 opponent
    // Digimon ＜Security A. -1＞.
    #[test]
    fn on_deletion_gives_two_seca() {
        let reg = Registry::new(vec![&CARD, &NSO4, &FOE_A, &FOE_B, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-NSO4", "EX8-034"]));
        g.players[1].battle.push(inst(10, &["T-FOEA"])); // suspended 8000 attack target
        g.players[1].battle[0].suspended = true;
        g.players[1].battle.push(inst(11, &["T-FOEB"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10, 11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.is_empty(),
            "Mammothmon was deleted in battle"
        );
        let seca_count = c.players[1]
            .battle
            .iter()
            .filter(|i| {
                i.buffs()
                    .iter()
                    .any(|b| matches!(b.kind, BuffKind::Keyword(Kw::SecurityAttack(-1))))
            })
            .count();
        assert_eq!(
            seca_count, 2,
            "both opponent Digimon gained ＜Security A. -1＞"
        );
    }

    // Inherited [When Attacking]: 1 opponent Digimon gets -4000 DP for the turn.
    #[test]
    fn inherited_when_attacking_debuffs_4000() {
        // Use the 8000-DP FOE_A so the -4000 debuff leaves it at 4000 DP (a 4000-DP target would be
        // reduced to 0 DP and deleted by the §17-1-3-1 rule check, leaving nothing to assert on).
        let reg = Registry::new(vec![&CARD, &TOP6, &FOE_A, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        // Mammothmon under a Lv.6 top so its inherited box is live (the top attacks).
        g.players[0].battle = vec![inst(1, &["EX8-034", "T-TOP6"])];
        g.players[1].battle = vec![inst(10, &["T-FOEA"])];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe survives -4000");
        assert!(
            foe.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(-4000))),
            "-4000 DP applied to the opponent's Digimon"
        );
    }
}
