//! BT14-026 Zudomon ACE（ズドモンACE） — Digimon / Blue / Lv.5 / DP 8000 / play 4 / digivolve Blue 3 from Lv.4
//! Traits: Sea Beast · Form Ultimate · Attribute Vaccine
//! [Effect]
//!   {Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without
//!     paying the cost.)
//!   [On Play][When Digivolving] Trash any 2 digivolution cards from your opponent's Digimon. Then,
//!     return 1 of your opponent's Digimon with no digivolution cards to the hand.
//! [Special Rule] ＜Overflow (-3)＞ (When this card would move from the battle area or under a card to
//!   another area, lose 3 memory.)
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2394 — the [On Play]/[When Digivolving] trash may take 1 digivolution card each from 2 of
//!   the opponent's Digimon (the 2 trashes can split across Digimon).
//!
//! References: §15-8-3-7, §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_026::BOUNCE_PICK;
use crate::decision::prompt::catalog::bt14_026::TRASH_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT14-026");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // ＜Blast Digivolve＞ "may digivolve" → OPTIONAL pick (0..=1); declining = decline the counter.
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

fn trash2_then_bounce_no_dv(ctx: &Ctx) -> RunResult {
    // (1) Trash any 2 digivolution cards across the opponent's Digimon (Q2394 split).
    let ops = trash_any_n_dv_under_opponent(ctx, 2, &TRASH_PICK)?;
    if ops.is_empty() {
        // Nothing to trash: the bounce is judged on the board as it stands.
        return then_bounce_bare(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        then_bounce_bare(ctx)
    }))
}

/// "Then, return 1 of your opponent's Digimon with no digivolution cards to the hand." — read on the
/// POST-trash board (§15-8-3-7): a Digimon step 1 stripped bare qualifies, and one whose trash was
/// blocked (a guard, a Tactimon redirect, stack immunity) still has its cards and does not.
fn then_bounce_bare(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &BOUNCE_PICK)?
            .first()
        {
            Some(victim) => Outcome::Sequence(vec![Op::ReturnToHand {
                iid: victim.clone(),
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT14-026",
    name: "ズドモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::SEA_BEAST],
    // §2-3-1-4: "ACE" is a name suffix, not part of the card name — match "Zudomon" too.
    also_named: &["ズドモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(3)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand}[Counter]",
                "［手札］【カウンター】",
                "［手札］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手札］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Trash any 2 digivolution cards from your opponent's Digimon. Then, return 1 of your opponent's Digimon with no digivolution cards to the hand.",
                "【登場時】【進化時】相手のデジモンの進化元を選んで2枚破棄する。その後、進化元を持たない相手のデジモン1体を手札に戻す。",
                "【登場時】【進化時】選擇並廢除2張對方數碼寶貝的進化元卡。之後，將對方1隻未持有進化元的數碼寶貝放回手牌。",
                "【登场时】【进化时】选择并丢弃对方数码宝贝的2张进化源。此后，将对方1只没有进化源的数码宝贝放回到其手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash2_then_bounce_no_dv(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash2_then_bounce_no_dv(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_TOP: CardDef = CardDef {
        number: "T-OTOP",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static U: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BARE: CardDef = CardDef {
        number: "T-BARE",
        name: "Baremon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn icons_and_alias() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT14-026"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::BlastDigivolve),
            "＜Blast Digivolve＞"
        );
        assert!(crate::test_name_is(&CARD, "ズドモン"));
        assert!(crate::test_name_is(&CARD, "ズドモンACE"));
    }

    // [On Play]: trash 2 dv-cards (split across 2 Digimon, Q2394), then bounce a now-no-dv Digimon.
    #[test]
    fn on_play_trashes_2_then_bounces_no_dv() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &U, &BARE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-026".into()];
        // Two opponent Digimon each with 1 dv-card → both become 0-dv after the split trash.
        g.players[1].battle.push(inst(20, &["T-U", "T-OTOP"]));
        g.players[1].battle.push(inst(21, &["T-U", "T-OTOP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // Both lost their dv-card; iid 20 was bounced (it had 0 dv-cards after the trash).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the 0-dv Digimon was bounced"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-OTOP"),
            "bounced to hand"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 21)
                .unwrap()
                .stack(),
            vec!["T-OTOP".to_string()],
            "iid 21 lost its dv-card"
        );
    }

    // §B-3b: step 1's trash is BLOCKED (the target's digivolution cards can't be trashed by
    // effects), so it still has one when the bounce resolves — it is NOT offered; only the genuinely
    // bare Digimon is. (The old pre-op prediction offered the shielded one.)
    #[test]
    fn blocked_trash_keeps_the_target_out_of_the_bounce_pool() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &U, &BARE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-026".into()];
        let mut shielded = inst(20, &["T-U", "T-OTOP"]);
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1].battle.push(inst(21, &["T-BARE"])); // genuinely 0-dv
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut bounce_options = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. }
                    if d.prompt.label.as_ref() == Some(&BOUNCE_PICK) =>
                {
                    bounce_options = Some(options.clone());
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .map(|i| i.stack().len()),
            Some(2),
            "the trash was blocked"
        );
        assert_eq!(
            bounce_options,
            Some(vec![21]),
            "only the genuinely bare Digimon is a bounce candidate"
        );
    }

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    // effects[2] [When Digivolving]: digivolving into Zudomon ACE shares the trash2-then-bounce body.
    #[test]
    fn when_digivolving_trashes_2_then_bounces() {
        let reg = Registry::new(vec![&CARD, &SRC4, &OPP_TOP, &U]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT14-026".into()];
        g.players[0].deck = vec!["T-S4".into()];
        g.players[1].battle.push(inst(20, &["T-U", "T-OTOP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the now-0-dv opponent was bounced via the [When Digivolving] box"
        );
        assert!(c.players[1].hand.iter().any(|x| x == "T-OTOP"));
    }

    // effects[0] {Hand}[Counter] <Blast Digivolve>: during the opponent's attack, blast-digivolve a
    // legal source into Zudomon ACE for free.
    #[test]
    fn blast_counter_from_hand_during_attack() {
        let reg = Registry::new(vec![&CARD, &SRC4, &BARE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BARE"])); // p0 attacker
        let mut src = inst(2, &["T-S4"]);
        src.suspended = true; // p1's blast source, suspended (attackable)
        g.players[1].battle.push(src);
        g.players[1].hand = vec!["BT14-026".into()];
        g.players[1].deck = vec!["T-S4".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::AwaitDecision
        );
        // §11-3-1: the counter window IS the declaration — take the only offer.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let mut r = e.answer_choice(Answer::Iids(vec![2]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { options, min, .. } if min > 0 => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let inst2 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("on field");
        assert_eq!(
            inst2.stack(),
            vec!["T-S4", "BT14-026"],
            "blast-digivolved into Zudomon ACE"
        );
        assert!(!c.players[1].hand.iter().any(|x| x == "BT14-026"));
    }
}
