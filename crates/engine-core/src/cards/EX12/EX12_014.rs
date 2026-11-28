//! EX12-014 Canoweissmon（カノーヴァイスモン） — Digimon / Red·Yellow / Lv.5 / DP 7000 / play cost 7 / Ultimate /
//!   Vaccine / [Sky Dragon]/[VB].
//! Digivolve (standard): Red·Yellow Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Gammamon] in text or w/[VB] trait: Cost 3
//! [Effect]
//!   ＜Decode (Lv.4 or lower w/[Gammamon] in text or w/[VB] trait)＞
//!   [On Play] [When Digivolving] You may place 1 level 5 or lower Digimon card with [Gammamon]
//!   in its text or the [VB] trait from your hand or trash as this Digimon's bottom digivolution
//!   card. Then, 1 of your Digimon may attack.
//! [Inherited]
//!   ＜Decode (Lv.4 or lower w/[Gammamon] in text or w/[VB] trait)＞ (When this Digimon would
//!   leave the battle area other than in battle, you may play 1 specified Digimon card from its
//!   digivolution cards without paying the cost.)
//! [Security] (none)
//!
//! References: Q6734, Q6735, §11.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_014::ATTACK_PICK;
use crate::decision::prompt::catalog::ex12_014::PLACE_PICK;

/// The shared spec half: a card with [Gammamon] in its text OR the [VB] trait.
fn gammamon_text_or_vb(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex12_014::TEXT_GAMMAMON.matches(&d)
        || crate::card_query::catalog::ex12_014::TRAIT_EXACT_1.matches(&d)
}

/// ＜Decode (Lv.4 or lower w/[Gammamon] in text or w/[VB] trait)＞ — printed AND inherited.
static DEC: DecodeSpec = DecodeSpec {
    level: Some(4),
    level_or_lower: true,
    is: Some(gammamon_text_or_vb),
    ..DecodeSpec::EMPTY
};

/// The main box's placeable card: a Lv.≤5 Digimon card matching the spec.
fn placeable(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && gammamon_text_or_vb(d)
}

/// `[On Play]`/`[When Digivolving]`: optionally bury 1 spec card from hand/trash at the stack
/// bottom, then 1 of your Digimon may attack.
fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(placeable))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let trash_cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(placeable))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let attack = |ctx: &Ctx| -> RunResult {
        let attackers = ctx.all_digimons(Filter::your_digimon());
        if attackers.is_empty() {
            return Ok(Outcome::Nothing);
        }
        Ok(
            match ctx
                .pick_from_iids_prompt(attackers, 0, 1, &ATTACK_PICK)?
                .first()
                .cloned()
            {
                Some(attacker) => Outcome::Sequence(vec![Op::OptionalDigimonAttack {
                    attacker,
                    scope: OptionalAttackScope::Any,
                    end_of_turn: false,
                }]),
                None => Outcome::Nothing,
            },
        )
    };
    if !(hand_cands.is_empty() && trash_cands.is_empty()) {
        let mut options: Vec<CardId> = Vec::new();
        let mut zones: Vec<CardZone> = Vec::new();
        for (_, c) in &hand_cands {
            options.push(c.clone());
            zones.push(CardZone::Hand);
        }
        for (_, c) in &trash_cands {
            options.push(c.clone());
            zones.push(CardZone::Trash);
        }
        if let Some(&ix) = ctx
            .pick_from_cards_zoned_prompt(options, zones, 0, 1, &PLACE_PICK)?
            .first()
        {
            if ix < hand_cands.len() {
                if let Some((hand_index, _)) = hand_cands.get(ix) {
                    return Ok(Outcome::then_sequence(
                        vec![Op::PlaceHandCardUnderAsDigivolution {
                            host: me,
                            hand_index: *hand_index,
                            bottom: true, // "as this Digimon's BOTTOM digivolution card"
                        }],
                        move |ctx, _| attack(ctx),
                    ));
                }
            } else if let Some((ti, _)) = trash_cands.get(ix - hand_cands.len()) {
                return Ok(Outcome::then_sequence(
                    vec![Op::PlaceTrashCardsUnder {
                        order: PlacementOrder::Choose,
                        player: ctx.controller,
                        host: me,
                        indices: vec![*ti],
                        below_top: false, // false = the stack bottom
                    }],
                    move |ctx, _| attack(ctx),
                ));
            }
        }
    }
    attack(ctx)
}

pub static CARD: CardDef = CardDef {
    number: "EX12-014",
    name: "カノーヴァイスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::SKY_DRAGON, crate::TypeTrait::VB],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // SDC "Lv.4 w/[VB] trait: Cost 3" (the trait half; no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["VB"],
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Gammamon] in text: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            in_text: Some(TextToken::Gammamon),
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Decode { spec: &DEC }],
    inherited_decode: &[&DEC],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] You may place 1 level 5 or lower Digimon card with [Gammamon] in its text or the [VB] trait from your hand or trash as this Digimon's bottom digivolution card. Then, 1 of your Digimon may attack.",
            "【登場時】【進化時】自分の手札/トラッシュから、Lv.5以下の、「ガンマモン」の記述があるか特徴「VB」を持つデジモンカード1枚をこのデジモンの進化元の下に置ける。その後、自分のデジモン1体でアタックできる。",
            "【登場時】【進化時】從我方手牌/廢卡區中，可將1張Lv.5以下、有記載「伽馬獸」或擁有「VB」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面。之後，可以使用我方1隻數碼寶貝進行攻擊。",
            "【登场时】【进化时】可以从我方的手牌/废弃区中，将1张等级不高于Lv.5，且记述有“伽马兽”或拥有“VB”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方。此后，可以用我方的1只数码宝贝进行攻击。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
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

    // A Lv.4 [VB] card (placeable; also the Decode play target).
    static VB4: CardDef = CardDef {
        number: "T-VB414",
        name: "T-VB414",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::VB],
        ..CardDef::EMPTY
    };
    // A Lv.6 [VB] card — fails the main box's Lv.≤5 cap.
    static VB6: CardDef = CardDef {
        number: "T-VB614",
        name: "T-VB614",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::VB],
        ..CardDef::EMPTY
    };
    // A ready friendly attacker for the "Then" step.
    static ATK: CardDef = CardDef {
        number: "T-ATK14",
        name: "T-ATK14",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL14",
        name: "T-SMALL14",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 Tamer whose [Main] deletes p0's battle iid 1 (drives the ＜Decode＞ leave).
    // Red Lv.4 digivolve target for the printed line (cost 4).
    static HOST4: CardDef = CardDef {
        number: "T-HOST414",
        name: "T-HOST414",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_DELETER: CardDef = CardDef {
        number: "T-OPPDEL14",
        name: "T-OPPDEL14",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 100;
        g
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &VB4, &VB6, &ATK, &SMALL, &OPP_DELETER, &HOST4])
    }

    #[test]
    fn data_lines() {
        assert_eq!(
            CARD.digivolve.len(),
            4,
            "Red + Yellow Lv.4 cost-4 lines + the Lv.4-[VB] SDC line + the [Gammamon]-text line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.in_text == Some(TextToken::Gammamon)
                    && r.level == Some(4)
                    && r.cost == 3),
            "the [Gammamon]-in-text SDC half"
        );
        assert_eq!(CARD.inherited_decode.len(), 1, "the inherited ＜Decode＞");
        // Q6735: the SDC text half carries the Lv.4 bound inside the pred.
        static G4: CardDef = CardDef {
            number: "T-G414",
            name: "ベテルガンマモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        assert!(
            (G4.level == 4
                && crate::TextRef::test_family(crate::TextFamily::Gammamon).matches(&G4)),
            "a Lv.4 Gammamon-text source qualifies"
        );
        assert!(
            !(CARD.level == 4
                && crate::TextRef::test_family(crate::TextFamily::Gammamon).matches(&CARD)),
            "Lv.5 Canoweissmon fails the Lv.4 bound"
        );
        assert!(
            gammamon_text_or_vb(LiveCard::loose(&VB4)),
            "the [VB] half of the spec"
        );
    }

    // [On Play]: place the trash [VB] card at the stack BOTTOM, then a ready Digimon attacks.
    #[test]
    fn on_play_places_from_trash_then_attacks() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-014".into()];
        g.players[0].trash = vec!["T-VB414".into()];
        g.players[0].battle.push(inst(1, &["T-ATK14"]));
        let mut sus = inst(10, &["T-SMALL14"]);
        sus.suspended = true;
        g.players[1].battle.push(sus);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the place gate pauses"
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert!(
            e.game().players[0].trash.is_empty(),
            "the place completed before the attack decision"
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // attack gate
        let mut r = e.answer_choice(Answer::Iids(vec![1])); // the ready attacker
        // The optional attack target: [decline, player, Digimon(10)] → mode 2.
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Number(2));
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Number(0));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "EX12-014"))
            .expect("Canoweissmon on the field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-VB414"),
            "placed as the BOTTOM digivolution card"
        );
        assert!(c.players[0].trash.is_empty(), "the card left the trash");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the \"Then\" attack deleted the suspended 2000-DP Digimon"
        );
        let atk = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(atk.suspended, "the attacker suspended on declare");
    }

    // A Lv.6 candidate is excluded: no place gate at all — the first pause is the attack gate.
    #[test]
    fn lv6_candidate_is_excluded_from_the_place() {
        let reg = registry();
        let mut g = game();
        g.players[0].hand = vec!["EX12-014".into()];
        g.players[0].trash = vec!["T-VB614".into()];
        g.players[0].battle.push(inst(1, &["T-ATK14"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // If the Lv.6 card were (wrongly) placeable this Bool would answer the PLACE gate and
        // a second decision (the attack gate) would still be pending — failing the Idle assert.
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "EX12-014"))
            .unwrap();
        assert_eq!(me.stack().len(), 1, "nothing was placed");
        assert!(c.players[0].trash.iter().any(|x| x == "T-VB614"));
    }

    // The printed ＜Decode＞: leaving other than in battle plays the matching under-card free.
    #[test]
    fn decode_plays_the_matching_under_card() {
        let reg = registry();
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["T-VB414", "EX12-014"]));
        g.players[1].battle.push(inst(10, &["T-OPPDEL14"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::ActivateMain { iid: 10 });
        assert_eq!(r, StepResult::AwaitDecision, "the ＜Decode＞ gate pauses");
        let r = e.answer_choice(Answer::Indices(vec![0]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-VB414")),
            "the Lv.4 [VB] under-card was played by ＜Decode＞"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX12-014"),
            "the deleted Canoweissmon went to the trash"
        );
    }

    // The in-text line, actually taken: it is a claim about a real digivolution, so it is proved
    // by completing one. The source deliberately FAILS every printed requirement, so the line that
    // got paid can only be this one.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "ガンマモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            traits: &[],
            ..CardDef::EMPTY
        };
        static COND_FILL: CardDef = CardDef {
            number: "T-CFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &COND_SRC, &COND_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(field(1, "T-CSRC"));
        g.players[0].hand = vec!["EX12-014".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![])],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the cost-3 conditional line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX12-014"),
            "digivolved onto the source"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Canoweissmon places the trash [VB] card at the stack bottom (the "Then" attack declined).
    #[test]
    fn when_digivolving_places_from_trash() {
        let reg = registry();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-HOST414"]));
        g.players[0].hand = vec!["EX12-014".into()];
        g.players[0].trash = vec!["T-VB414".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision,
            "the place gate pauses"
        );
        let mut r = e.answer_choice(Answer::Indices(vec![0])); // pick the trash [VB] card
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Iids(vec![])); // decline the "Then" attack
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Canoweissmon on the field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-VB414"),
            "placed as the BOTTOM digivolution card"
        );
        assert!(c.players[0].trash.is_empty(), "the card left the trash");
    }
}
