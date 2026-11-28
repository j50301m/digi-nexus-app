//! EX9-067 Mirai Kinosaki（城之崎観来） — Tamer / Yellow / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Puppet] or [LIBERATOR] trait
//!     among them to the hand. Return the rest to the bottom of the deck.
//!   [Your Turn] When any of your Digimon digivolve into a [Puppet] trait Digimon, by returning this
//!     Tamer to the bottom of the deck, you may play 1 [Arisa Kinosaki] or 1 [Puppet] trait Digimon
//!     card from your hand with the play cost reduced by 3.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: Q4827, §15-7, §15-7-5, §7-1-3.

use crate::card_query::catalog::ex9_067 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex9_067::GROUP_ADD_PUPPET_LIB;

use crate::decision::prompt::catalog::ex9_067::PLAY_GATE;
use crate::decision::prompt::catalog::ex9_067::PLAY_PICK;
use crate::decision::prompt::catalog::ex9_067::REVEAL_ADD;

/// The `[On Play]` add filter: a card with the [Puppet] OR [LIBERATOR] trait.
fn puppet_or_liberator(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex9_067::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex9_067::TRAIT_EXACT_2.matches(&d)
}

/// The `[Your Turn]` play candidate: a Digimon named [Arisa Kinosaki] OR any [Puppet]-trait Digimon.
fn arisa_or_puppet_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && (d.matches_name(&query::NAME_EXACT_1)
            || crate::card_query::catalog::ex9_067::TRAIT_EXACT_1.matches(&d))
}

/// effect[0] `[On Play]`: reveal top 3, add 1 [Puppet]/[LIBERATOR] to hand, the rest to the deck bottom.
fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = deck top = the last Vec element; `o < look <= len` keeps the index in range.
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // "add 1 [Puppet]/[LIBERATOR] card among them" — forced up to the available maximum (≤1).
            let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, puppet_or_liberator);
            let n = eligible.len().min(1) as u8;
            let to_hand = ctx.pick_grouped_from_revealed_prompt(
                &reveal,
                vec![RevealGroup {
                    label: GroupLabel::Text(GROUP_ADD_PUPPET_LIB.clone()),
                    eligible,
                    min: n,
                    max: n,
                }],
                &REVEAL_ADD,
            )?;
            // The unselected revealed cards go to the deck bottom (the the owned reveal batch default routing).
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// Hand candidates: an [Arisa Kinosaki] OR [Puppet]-trait Digimon, by hand index (affordability is
/// NOT a gate, §4-1 — memory may go negative; the reduced remainder just floors at 0).
fn play_candidates(ctx: &Ctx) -> Vec<usize> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| arisa_or_puppet_digimon(&d))
        })
        .map(|(i, _)| i)
        .collect()
}

/// effect[1] `[Your Turn]`: when your Digimon digivolve into a [Puppet] Digimon, return this Tamer to
/// the deck bottom and play 1 [Arisa Kinosaki]/[Puppet] Digimon from your hand at cost −3.
const WHEN_DIGIVOLVE_PLAY_REDUCED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Digivolved { iid, .. } = &ctx.event else {
            return false;
        };
        let host = iid.clone();
        // "ANY OF YOUR Digimon digivolve INTO a [Puppet] Digimon" — own side + the NEW top carries [Puppet]
        // (after a digivolve the digivolved-into card is the top).
        if crate::find_instance(ctx.game, &host).is_none_or(|(o, _)| o != ctx.controller)
            || !top_card_def(ctx.game, ctx.registry, host)
                .is_some_and(|d| crate::card_query::catalog::ex9_067::TRAIT_EXACT_1.matches(&d))
        {
            return false;
        }
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        // "you may play …" — §15-7-5: the offer stands whenever the return cost is payable; the hand pool
        // is read after it.

        // "by returning this Tamer to the bottom of the deck" (cost), then the reduced-by-3 play.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLAY_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the hand is read, and chosen from, on the post-cost board.
            let cands = play_candidates(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            let Some(index) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j).copied())
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                player: p,
                zone: Zone::Hand,
                index,
                payment: Payment::PrintedCost { discount: 3 }, // "with the play cost reduced by 3" — a discount, still pays the remainder
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX9-067",
    name: "城之崎観来",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Puppet] or [LIBERATOR] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「パペット型」/「リベレイター」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「玩偶型」/「界放者」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“玩偶型”/“界放者”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon digivolve into a [Puppet] trait Digimon, by returning this Tamer to the bottom of the deck, you may play 1 [Arisa Kinosaki] or 1 [Puppet] trait Digimon card from your hand with the play cost reduced by 3.",
                "【自分のターン】自分のデジモンが特徴に「パペット型」を持つデジモンに進化したとき、このテイマーをデッキの下に戻すことで、自分の手札から、「城之崎有紗」か特徴に「パペット型」を持つデジモンカード1枚を支払う登場コスト-3で登場できる。",
                "【我方回合】我方數碼寶貝進化成擁有「玩偶型」特徵的數碼寶貝時，將此馴獸師放回卡組下面，從我方手牌中，1張「城之崎有紗」或擁有「玩偶型」特徵的數碼寶貝卡耗費登場消耗值-3即可登場。",
                "【我方的回合】当我方数码宝贝进化成拥有“玩偶型”特征的数码宝贝时，可将此驯兽师放回到卡组最下方，并可以从我方的手牌中，以需支付的登场费用-3登场1张“城之崎有纱”或1张拥有“玩偶型”特征的数码宝贝卡牌。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_DIGIVOLVE_PLAY_REDUCED_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Puppet]-trait card (the [On Play] add candidate + the [Your Turn] hand play candidate).
    static PUPPET: CardDef = CardDef {
        number: "T-PUP",
        name: "ピノッキモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // A [Puppet]-trait Lv.4 digivolved-INTO top (arms the [Your Turn] trigger), with a Lv.3 line.
    static PUPPET4: CardDef = CardDef {
        number: "T-PUP4",
        name: "ピノッキモン4",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::PUPPET],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.3 base to digivolve from.
    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A NON-[Puppet] Lv.4 top (same line) — the trait gate must reject it.
    static PLAIN4: CardDef = CardDef {
        number: "T-PL4",
        name: "Plain4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3, add the lone [Puppet] to hand, the rest go to the deck bottom (not trashed).
    #[test]
    fn on_play_adds_puppet_rest_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &PUPPET, &PLAIN, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[0].hand = vec!["EX9-067".into()];
        // Deck top→down: PUPPET (offset 0), PLAIN (1), OPP (2 = deck front).
        g.players[0].deck = vec!["T-OPP".into(), "T-PLN".into(), "T-PUP".into()];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let picks: Vec<usize> =
                        groups.iter().flat_map(|g| g.eligible.clone()).collect();
                    e.answer_choice(Answer::Indices(picks))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PUP"),
            "the [Puppet] card added to hand"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|x| x == "T-PLN" || x == "T-OPP"),
            "the rest are NOT trashed"
        );
        // The Tamer left the hand (played) but the two non-added revealed cards stayed in the deck.
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 1,
            "1 card left the deck (the add)"
        );
    }

    // [Your Turn]: digivolve INTO a [Puppet] top → return the Tamer + play a [Puppet] Digimon at cost −3.
    #[test]
    fn digivolve_into_puppet_returns_tamer_and_plays_reduced() {
        let reg = Registry::new(vec![&CARD, &PUPPET4, &BASE3, &PUPPET, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-067"])); // the Tamer
        g.players[0].battle.push(on_field(2, &["T-B3", "T-PUP4"])); // digivolved INTO [Puppet]
        g.players[0].hand = vec!["T-PUP".into()]; // a [Puppet] Digimon to play at cost -3
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Indices(vec![0]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-067".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 2,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenYouDigivolve,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let ops = common::flatten_paid(&ctx, CARD.effects[1].test_run(&ctx).expect("no pause"));
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::ReturnToDeckBottom { iid: 1, .. })),
            "returns this Tamer to the deck bottom (the cost), got {ops:?}"
        );
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::PlayCardFromZone {
                    payment: Payment::PrintedCost { discount: 3 },
                    zone: Zone::Hand,
                    ..
                }
            )),
            "plays the hand card with the play cost reduced by 3, got {ops:?}"
        );
    }

    // effect[1] `[Your Turn]` end-to-end: a REAL digivolve into a [Puppet] Lv.4 fires the observer on
    // the separate Tamer instance, which returns itself to the deck bottom and plays the hand
    // [Puppet] Digimon at cost 5 − 3.
    #[test]
    fn digivolve_into_puppet_end_to_end() {
        let reg = Registry::new(vec![&CARD, &PUPPET4, &BASE3, &PUPPET, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-067"])); // the observer Tamer
        g.players[0].battle.push(on_field(2, &["T-B3"])); // the Lv.3 that digivolves
        g.players[0].hand = vec!["T-PUP4".into(), "T-PUP".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            &[Answer::Bool(true), Answer::Indices(vec![0])], // the lone [Puppet] hand candidate
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Tamer left the field as the cost"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("EX9-067"),
            "…to the BOTTOM of the deck"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PUP")),
            "the [Puppet] Digimon was played"
        );
        assert_eq!(
            c.memory,
            8 - 2 - (5 - 3),
            "the Lv.3 line cost 2, then the play cost 5 reduced by 3"
        );
    }

    #[test]
    fn declining_the_reduced_play_keeps_the_returned_tamer_cost() {
        let reg = Registry::new(vec![&CARD, &PUPPET4, &BASE3, &PUPPET, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 8;
        g.players[0].battle.push(on_field(1, &["EX9-067"]));
        g.players[0].battle.push(on_field(2, &["T-B3"]));
        g.players[0].hand = vec!["T-PUP4".into(), "T-PUP".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            &[Answer::Bool(true), Answer::Indices(vec![])],
        );
        assert_eq!(
            e.committed().players[0]
                .deck
                .first()
                .map(|card| card.as_str()),
            Some("EX9-067")
        );
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PUP".to_string())
        );
    }

    // [Your Turn] negative: digivolving into a NON-[Puppet] top → nothing (revert-proof trait gate).
    #[test]
    fn digivolve_into_non_puppet_does_nothing() {
        let reg = Registry::new(vec![&CARD, &PLAIN4, &BASE3, &PUPPET]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-067"]));
        g.players[0].battle.push(on_field(2, &["T-B3", "T-PL4"])); // digivolved into a NON-[Puppet] top
        g.players[0].hand = vec!["T-PUP".into()];
        let no: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-067".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 2,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenYouDigivolve,
            None,
            None,
            None,
            &no,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "digivolving into a non-[Puppet] top never returns the Tamer"
        );
    }

    // §15-7-5: an empty hand pool does not hide the gate — the return cost is payable, so the offer
    // stands, and accepting it really returns the Tamer with nothing to play.
    #[test]
    fn the_gate_is_offered_with_no_hand_candidate() {
        let reg = Registry::new(vec![&CARD, &PUPPET4, &BASE3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX9-067"]));
        g.players[0].battle.push(on_field(2, &["T-B3", "T-PUP4"])); // [Puppet] top
        g.players[0].hand = vec!["T-PLN".into()]; // no [Arisa]/[Puppet] Digimon
        let yes = [Answer::Optional(Some(Box::new(Answer::Bool(true))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-067".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 2,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenYouDigivolve,
            None,
            None,
            None,
            &yes,
            0,
        ))
        .test_activation();
        let ops = common::flatten_paid(&ctx, CARD.effects[1].test_run(&ctx).expect("no pause"));
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::ReturnToDeckBottom { iid: 1, .. })),
            "the cost is paid even with nothing to play, got {ops:?}"
        );
        assert!(
            !ops.iter()
                .any(|o| matches!(o, crate::OpData::PlayCardFromZone { .. })),
            "…and nothing is played, got {ops:?}"
        );
    }

    // [Security]: a checked Mirai is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, &["T-OPP"])); // attacker
        g.players[0].security = vec!["EX9-067".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| d.kind.selection_kind())
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX9-067")),
            "the Tamer played from security for free"
        );
    }
}
