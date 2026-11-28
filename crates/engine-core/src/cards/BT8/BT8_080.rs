//! BT8-080 Myotismon（ヴァンデモン） — Purple Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Undead], Virus.
//! Digivolve: Purple Lv.4: Cost 3.
//! Effect: [When Digivolving] Trash the top 2 cards of your deck. Then, you may play 1 [Yukio Oikawa]
//!         from your trash without paying its memory cost.
//! Inherited: [On Deletion] If this Digimon has [Myotismon] in its name, you may play 1 [Yukio
//!            Oikawa] from your hand or trash suspended without paying its memory cost.
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]`: a two-step effect. Step 1 = `Op::TrashTopDeck { n: 2 }`;
//!   the continuation ("Then, you may play 1 [Yukio Oikawa] from your trash for free") reads the
//!   trash as it stands AFTER the mill (§15-8-3-7), so a freshly-milled copy is a candidate. A
//!   single optional "you may [play] 1" → a labeled yes/no gate, then (on yes) a mandatory labeled
//!   card pick (skipped when no candidate). [Yukio Oikawa] is a Tamer, so it enters as a Tamer
//!   instance.
//! - effect[1] INHERITED `[On Deletion]`: gated on the deleted Digimon's TOP name containing
//!   [Myotismon] (`Event::Deleted.top` — "this Digimon" = the active top of the stack that was just
//!   deleted, which carries Myotismon when Myotismon digivolved/stayed as the face), then an OPTIONAL
//!   "you may play 1 [Yukio Oikawa] from your hand OR trash SUSPENDED for free" — candidates across
//!   both zones, labeled yes/no gate → mandatory pick → `Op::PlayCardFromZone { free, enters_suspended:
//!   true }`. Live as an inherited (under-card) effect (`ActiveAt::Inherited`).

use crate::card_query::catalog::bt8_080 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_080::PLAY_DELETION_GATE;
use crate::decision::prompt::catalog::bt8_080::PLAY_DELETION_PICK;
use crate::decision::prompt::catalog::bt8_080::PLAY_TRASH_PICK;

fn is_yukio_oikawa(def: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&def)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // Step 1: "Trash the top 2 cards of your deck."
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDeck {
            player: ctx.controller,
            n: 2,
        }],
        |ctx, _applied| play_yukio_from_trash(ctx),
    ))
}

/// "Then, you may play 1 [Yukio Oikawa] from your trash without paying its memory cost" — the
/// trash is read as it stands after the mill (§15-8-3-7), so a just-milled copy is a candidate.
fn play_yukio_from_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(is_yukio_oikawa))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    // Single optional "you may play 1": labeled gate first, then a mandatory pick (skip if no cand).
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some((index, _)) = ctx
        .for_play(
            ctx.controller,
            CardZone::Trash,
            ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_TRASH_PICK),
        )?
        .first()
        .and_then(|&j| cands.get(j))
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        payment: Payment::WithoutPaying,
        player: p,
        zone: Zone::Trash,
        index,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

fn on_deletion_play(ctx: &ActivationCtx) -> RunResult {
    // "If this Digimon has [Myotismon] in its name" — the deleted stack's TOP carries the name.
    if !ctx
        .event
        .deleted_facts()
        .is_some_and(|facts| facts.matches_name(&query::NAME_CONTAINS_MYOTISMON))
    {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    // Candidates = [Yukio Oikawa] in hand and/or trash, carried as (zone, index).
    let mut cands: Vec<(Zone, usize, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if ctx.registry.get(c).is_some_and(is_yukio_oikawa) {
                cands.push((Zone::Hand, i, c.clone()));
            }
        }
        for (i, c) in ctx.game.trash(p).iter().enumerate() {
            if ctx.registry.get(c).is_some_and(is_yukio_oikawa) {
                cands.push((Zone::Trash, i, c.clone()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_DELETION_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
        let zones: Vec<CardZone> = cands
            .iter()
            .map(|(z, _, _)| match z {
                Zone::Hand => CardZone::Hand,
                _ => CardZone::Trash,
            })
            .collect();
        let chosen = ctx.for_play(
            ctx.controller,
            CardZone::Hand,
            ctx.pick_from_cards_zoned_prompt(opts, zones, 1, 1, &PLAY_DELETION_PICK),
        )?;
        let Some((zone, index, _)) = chosen.first().and_then(|&j| cands.get(j).cloned()) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: true,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-080",
    name: "ヴァンデモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::UNDEAD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Trash the top 2 cards of your deck. Then, you may play 1 [Yukio Oikawa] from your trash without paying its memory cost.",
                "【進化時】自分のデッキの上から2枚破棄する。その後、自分のトラッシュから、「及川悠紀夫」1枚をコストを支払わずに登場できる。",
                "【進化時】從我方卡組最上面廢除2張卡片。之後，從我方廢卡區中，1張「及川悠紀夫」不需耗費消耗值即可登場。",
                "【进化时】丢弃我方卡组最上方的2张卡牌。此后，可以从我方的废弃区中，不支付费用登场1张“及川悠纪夫”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If this Digimon has [Myotismon] in its name, you may play 1 [Yukio Oikawa] from your hand or trash suspended without paying its memory cost.",
                "【消滅時】このデジモンが名称に「ヴァンデモン」を含んでいたとき、自分の手札かトラッシュから、「及川悠紀夫」1枚をコストを支払わずにレスト状態で登場できる。",
                "【消滅時】當此數碼寶貝在名稱包含「吸血魔獸」時，從我方的手牌或廢卡區中，1張「及川悠紀夫」不需耗費消耗值即可登場。",
                "【消灭时】当此数码宝贝的名称中包含“吸血魔兽”时，可以从我方的手牌或废弃区中，不支付费用登场1张休息状态的“及川悠纪夫”。",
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
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE4: CardDef = CardDef {
        number: "T-BASE4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static YUKIO: CardDef = CardDef {
        number: "T-YUKIO",
        name: "及川悠紀夫",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A top that carries [Myotismon] (so the inherited [On Deletion] name-gate passes) and is weak.
    static MALO: CardDef = CardDef {
        number: "T-MALO",
        name: "ベリアルヴァンデモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    // An attacker to delete the stack in battle.
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: mill 2, then play [Yukio Oikawa] from trash for free (the only candidate).
    #[test]
    fn digivolving_mills_two_and_plays_yukio_from_trash() {
        let reg = Registry::new(vec![&CARD, &BASE4, &YUKIO, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE4"], false)); // Lv.4 purple source
        g.players[0].hand = vec!["BT8-080".into()];
        g.players[0].trash = vec!["T-YUKIO".into()]; // the Tamer to play free
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()]; // 1 draw + 2 mill
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options.iter().position(|c| c == "T-YUKIO").unwrap();
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-YUKIO".to_string()]),
            "Yukio Oikawa played as a Tamer instance"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-YUKIO"),
            "left the trash"
        );
        assert_eq!(
            c.players[0].trash.len(),
            2,
            "the 2 milled cards are in the trash"
        );
        // Only the digivolve cost (3) was paid; the Yukio play itself is free (no extra spend).
        assert_eq!(
            c.memory,
            mem_before - 3,
            "the digivolve cost 3; the Yukio play added nothing"
        );
    }

    // [When Digivolving]: declining the gate mills 2 but plays nothing.
    #[test]
    fn digivolving_decline_plays_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE4, &YUKIO, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE4"], false));
        g.players[0].hand = vec!["BT8-080".into()];
        g.players[0].trash = vec!["T-YUKIO".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { min: 0, .. } => {
                    e.answer_choice(Answer::Indices(vec![]))
                } // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-YUKIO"),
            "Yukio stayed in trash"
        );
        assert_eq!(
            c.players[0].trash.len(),
            3,
            "trash = original Yukio + 2 milled"
        );
    }

    // The continuation reads the trash AFTER the mill — a [Yukio Oikawa] that was the
    // 2nd card of the deck (no Yukio in the trash beforehand) is milled by step 1 and is the one
    // candidate the step-2 pick offers; it is played from the trash.
    #[test]
    fn digivolving_offers_the_freshly_milled_yukio() {
        let reg = Registry::new(vec![&CARD, &BASE4, &YUKIO, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE4"], false));
        g.players[0].hand = vec!["BT8-080".into()];
        // Deck bottom→top: FILL, YUKIO, FILL, FILL. The §8-1-3 draw takes the top FILL; the mill
        // then trashes FILL + YUKIO. The trash starts EMPTY (no pre-existing candidate).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-YUKIO".into(),
            "T-FILL".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut offered = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    offered = Some(options.clone());
                    let idx = options.iter().position(|c| c == "T-YUKIO").expect("Yukio");
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // A single candidate may be auto-resolved; when asked, only the milled Yukio was offered.
        if let Some(opts) = offered {
            assert_eq!(opts, vec!["T-YUKIO".to_string()]);
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-YUKIO".to_string()]),
            "the just-milled Yukio Oikawa was played"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-FILL".to_string()],
            "the other milled card stays; the Yukio left the trash"
        );
    }

    // Inherited [On Deletion]: a Myotismon-named top deleted in battle → may play Yukio from hand
    // SUSPENDED for free (with Myotismon as a digivolution card under that top).
    #[test]
    fn on_deletion_plays_yukio_suspended_from_hand() {
        let reg = Registry::new(vec![&CARD, &MALO, &YUKIO, &ATK, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn; p0's stack will be attacked & deleted
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // p0's stack: Myotismon under a Myotismon-named top (MaloMyotismon), weak DP → dies in battle.
        // SUSPENDED so the opponent's plain attacker may legally target it (§11-2-7-1).
        g.players[0]
            .battle
            .push(inst(1, &["BT8-080", "T-MALO"], true));
        g.players[0].hand = vec!["T-YUKIO".into()]; // the Yukio to play for free, suspended
        g.players[1].battle.push(inst(10, &["T-ATK"], false)); // p1 attacker, 9000 > 1000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options.iter().position(|c| c == "T-YUKIO").unwrap();
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let yukio = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack() == vec!["T-YUKIO".to_string()])
            .expect("Yukio Oikawa played from hand");
        assert!(yukio.suspended, "it entered suspended");
        assert!(c.players[0].hand.is_empty(), "Yukio left the hand");
    }

    // Inherited [On Deletion]: if the deleted top is NOT a Myotismon, the effect does nothing.
    #[test]
    fn on_deletion_no_myotismon_name_does_nothing() {
        let reg = Registry::new(vec![&CARD, &YUKIO, &ATK, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // Myotismon under a NON-Myotismon top (Fillmon) → name gate fails. SUSPENDED so the attack
        // is legal and the stack IS deleted — proving the name gate (not a no-op) skips the play.
        g.players[0]
            .battle
            .push(inst(1, &["BT8-080", "T-FILL"], true));
        g.players[0].hand = vec!["T-YUKIO".into()];
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-YUKIO"),
            "Yukio stayed in hand (name gate failed)"
        );
    }
}
