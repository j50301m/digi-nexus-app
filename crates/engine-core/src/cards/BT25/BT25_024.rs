//! BT25-024 Lekismon（レキスモン） — Digimon / Blue / Lv.4 / DP 5000 / play 4 / Champion / Data /
//!   [Beastkin]/[Iliad]/[TS].
//! Digivolve: Blue/Red Lv.3: Cost 2 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2
//! [Effect]
//!   [On Play] [When Digivolving] ＜Draw 1＞
//!   [Your Turn] When your Digimon are played or digivolve, if any of them are red, this Digimon
//!     may digivolve into [Crescemon] in the trash with the cost reduced by 1.
//! [Inherited]
//!   ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)
//! Q&A: (official Q&A site down — none available)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_024::TRASH_DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt25_024::TRASH_DIGIVOLVE_PICK;

/// `[On Play]`/`[When Digivolving]`: ＜Draw 1＞.
fn draw_one(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

/// The shared `[Your Turn]` red-observer body (BT25-024 → [Crescemon] −1; BT25-026 reuses the
/// shape with its own name/discount): one of YOUR Digimon was played or digivolved and is red →
/// this Digimon may digivolve into the named card in the trash, cost reduced by `discount`.
pub fn red_observer_trash_digivolve(
    ctx: &ActivationCtx,
    into_name: &crate::NameRef,
    discount: i32,
    gate: &'static PromptRef,
    pick: &'static PromptRef,
) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "your Digimon are played or digivolve" — scope the event's subject to YOUR side.
    if !your_played_or_digivolved(ctx).into_iter().any(|iid| {
        ctx.game
            .effective_colors(ctx.registry, &iid)
            .contains(&Color::Red)
    }) {
        return Ok(Outcome::Nothing);
    }
    // Trash cards named exactly `into_name` that this host can digivolve into.
    let cands: Vec<usize> = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt25_024::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.printed_card_type() == CardType::Digimon && into_name.matches(&d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(gate, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.trash(ctx.controller).get(i).cloned())
            .collect();
        let Some(&j) = ctx.pick_from_cards_prompt(opts, 1, 1, pick)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&trash_index) = cands.get(j) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: me,
            trash_index,
            payment: Payment::PrintedCost { discount },
            requirements: crate::effect_evolution::catalog::bt25_024::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn red_observer_into_crescemon(ctx: &ActivationCtx) -> RunResult {
    red_observer_trash_digivolve(
        ctx,
        &crate::card_query::catalog::bt25_024::NAME_EXACT_1,
        1,
        &TRASH_DIGIVOLVE_GATE,
        &TRASH_DIGIVOLVE_PICK,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT25-024",
    name: "レキスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        // §4-24: the printed Blue/Red line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[TS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEASTKIN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] ＜Draw 1＞",
                "【登場時】【進化時】≪1ドロー≫",
                "【登場時】【進化時】《1抽》",
                "【登场时】【进化时】《抽1张卡》",
            ),
        },
        EffectText {
            passive: &[],
            id: "observe-play-digivolve",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When your Digimon are played or digivolve, if any of them are red, this Digimon may digivolve into [Crescemon] in the trash with the cost reduced by 1.",
                "【自分のターン】自分のデジモンが登場/進化したとき、そのデジモンが赤なら、このデジモンをトラッシュの「クレシェモン」に支払うコスト-1で進化できる。",
                "【我方回合】我方數碼寶貝登場/進化時，若該數碼寶貝為紅色，此數碼寶貝可以耗費消耗值-1進化成廢卡區中的「新月獸」。",
                "【我方的回合】当我方的数码宝贝登场/进化时，若该数码宝贝为红色，则可以将此数码宝贝以需支付的费用-1进化成废弃区中的“新月兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_one(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_one(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| red_observer_into_crescemon(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A trash [Crescemon] whose special line "Lv.4 w/[TS]: Cost 3" accepts Lekismon.
    static CRESCEMON: CardDef = CardDef {
        number: "T-CRESC",
        name: "クレシェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        }],
        traits: &[
            crate::TypeTrait::WIZARD,
            crate::TypeTrait::ILIAD,
            crate::TypeTrait::TS,
        ],
        ..CardDef::EMPTY
    };
    static RED3: CardDef = CardDef {
        number: "T-RED3",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BLUE3: CardDef = CardDef {
        number: "T-BLUE3",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] draws 1.
    #[test]
    fn on_play_draws_one() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT25-024".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Number(2)],
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-FILL".to_string()], "＜Draw 1＞");
        assert_eq!(c.players[0].deck.len(), 2);
        assert_eq!(c.players[0].battle.len(), 1);
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("BT25-024")
        );
        assert_eq!(c.memory, 4);
    }

    // [When Digivolving] (effect index 1): digivolving into Lekismon draws 1.
    #[test]
    fn when_digivolving_draws_one() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BLUE3"]));
        g.players[0].hand = vec!["BT25-024".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(2)],
        );
        let c = e.committed();
        // The played BT25-024 leaves the hand (-1), the §8-1-3 digivolve draw (+1), then this
        // card's own ＜Draw 1＞ (+1): net +1 from the original 1-card hand.
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "the §8-1-3 draw plus ＜Draw 1＞"
        );
    }

    // [Your Turn]: a RED Digimon is played → Lekismon may digivolve into the trash [Crescemon];
    // the accepting line costs 3, reduced by 1 → 2 memory paid (plus the red play's own 2).
    #[test]
    fn red_play_offers_trash_crescemon_digivolve() {
        let reg = Registry::new(vec![&CARD, &CRESCEMON, &RED3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-024"]));
        g.players[0].hand = vec!["T-RED3".into()];
        g.players[0].trash = vec!["T-CRESC".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("T-CRESC")),
            "Lekismon digivolved into the trash Crescemon"
        );
        assert!(c.players[0].trash.is_empty(), "the trash copy was consumed");
        // 8 − 2 (red play) − (3 − 1) (reduced digivolve) = 4.
        assert_eq!(c.memory, 4, "the line cost 3 was paid at −1");
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the §8-1-3 digivolve bonus draw happened"
        );
    }

    // A non-red play must not offer the digivolve.
    #[test]
    fn non_red_play_offers_nothing() {
        let reg = Registry::new(vec![&CARD, &CRESCEMON, &BLUE3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-024"]));
        g.players[0].hand = vec!["T-BLUE3".into()];
        g.players[0].trash = vec!["T-CRESC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                panic!("a non-red play must not offer the trash digivolve");
            }
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("BT25-024")),
            "Lekismon unchanged"
        );
    }
}
