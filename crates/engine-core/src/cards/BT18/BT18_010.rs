//! BT18-010 Bokomon（ボコモン） — Digimon / Red / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine / [Mutant].
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Hybrid] or [Ten
//!         Warriors] trait and 1 red Tamer card with inherited effects among them to the hand. Return
//!         the rest to the bottom of the deck.
//!         [Your Turn] [Once Per Turn] When any of your Digimon or Tamers digivolve into Digimon with
//!         the [Hybrid] or [Ten Warriors] trait, gain 1 memory.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2912 — if cards that are targets of this effect are revealed, you MUST add as many as
//!      possible (each slot is mandatory when a candidate exists).
//!
//! References: Q2717.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt18_010::GROUP_HYBRID_OR_TEN_WARRIORS;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt18_010::GROUP_RED_TAMER_WITH_INHERITED;

use crate::decision::prompt::catalog::bt18_010::ADD_HYBRID;
use crate::decision::prompt::catalog::bt18_010::ADD_TAMER;

/// "[Hybrid] or [Ten Warriors] trait" — any card type, ANY of the two traits.
fn hybrid_or_ten_warriors(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt18_010::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt18_010::TRAIT_EXACT_2.matches(&d)
}

/// "a red Tamer card with inherited effects" (Q2717 idiom): a RED Tamer whose lower text has an
/// "Inherited Effect" box — i.e. it carries at least one INHERITED-scoped box. A Tamer with ONLY a
/// `[Security]` box (`ActiveAt::Security`) is excluded (the `ActiveAt::Inherited`-only test).
fn red_tamer_with_inherited(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.has_color(Color::Red) && d.has_inherited_box()
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // ONE window: slot 1 a [Hybrid]/[Ten Warriors] card, slot 2 a red
            // Tamer-with-inherited — each mandatory when present (Q2912); "a DIFFERENT revealed card" is
            // the window's unconditional cross-role exclusion.
            let hybrid_offsets: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, hybrid_or_ten_warriors);
            let tamer_offsets: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, red_tamer_with_inherited);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_HYBRID.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_HYBRID_OR_TEN_WARRIORS.clone()),
                            eligible: hybrid_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_TAMER.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_RED_TAMER_WITH_INHERITED.clone()),
                            eligible: tamer_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// `[Your Turn][Once Per Turn]` when one of YOUR Digimon/Tamers digivolves into a Digimon with the
/// [Hybrid]/[Ten Warriors] trait → gain 1 memory.
fn digivolve_into_hybrid_gain(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Digivolved { iid, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let dgm = iid.clone();
    // "one of YOUR Digimon or Tamers digivolves into a Digimon with [Hybrid]/[Ten Warriors]" — the new
    // top must belong to the controller (any spirit/standard digivolve routes through here).
    if crate::find_instance(ctx.game, &dgm).is_none_or(|(o, _)| o != ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    // Read the new top's printed def for the trait (the digivolved-into Digimon).
    let into_is_hybrid = top_card_def(ctx.game, ctx.registry, dgm)
        .is_some_and(|d| d.is_digimon() && hybrid_or_ten_warriors(&d));
    if !into_is_hybrid {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-010",
    name: "ボコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MUTANT],
    effect_texts: &[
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Hybrid] or [Ten Warriors] trait and 1 red Tamer card with inherited effects among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「ハイブリッド体」/「十闘士」を持つカード1枚と進化元効果を持つ赤のテイマーカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「混合體」/「十鬥士」特徵的卡片和1張持有進化元效果的紅色馴獸師卡加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“混合体”/“十斗士”特征的卡牌和1张拥有进化源效果的红色驯兽师卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When any of your Digimon or Tamers digivolve into Digimon with the [Hybrid] or [Ten Warriors] trait, gain 1 memory.",
                "【自分のターン】[ターンに1回]自分のデジモン/テイマーが特徴に「ハイブリッド体」/「十闘士」を持つデジモンに進化したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方數碼寶貝/馴獸師進化成擁有「混合體」/「十鬥士」特徵的數碼寶貝時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方数码宝贝/驯兽师进化成拥有“混合体”/“十斗士”特征的数码宝贝时，内存值+1。",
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
        Effect::new(
            When::WhenYourDigimonOrTamerDigivolves,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| digivolve_into_hybrid_gain(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HYBRID_D: CardDef = CardDef {
        number: "T-HYB",
        name: "Hybridmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::Hybrid,
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A RED Tamer WITH an inherited box (a [Your Turn] inherited persistent grant) → qualifies.
    static RED_TAMER_INH: CardDef = CardDef {
        number: "T-RTI",
        name: "RedInheritamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(1000)]),
        }],
        ..CardDef::EMPTY
    };
    // A BLUE Tamer with an inherited box → wrong colour, excluded.
    static BLUE_TAMER_INH: CardDef = CardDef {
        number: "T-BTI",
        name: "BlueInheritamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(1000)]),
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED3: CardDef = CardDef {
        number: "T-R3",
        name: "Red3mon",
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

    fn drive_grouped(e: &mut Engine<'_>, mut r: StepResult) -> StepResult {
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
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        r
    }

    // [On Play]: reveal Hybrid + red Tamer-with-inherited + filler → add BOTH (distinct), filler to bottom.
    #[test]
    fn on_play_adds_hybrid_and_red_inherited_tamer() {
        let reg = Registry::new(vec![&CARD, &HYBRID_D, &RED_TAMER_INH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-010".into()];
        // offsets 0/1/2 = HYB / RTI / FILLER (top = last Vec element).
        g.players[0].deck = vec!["T-F".into(), "T-RTI".into(), "T-HYB".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let r = drive_grouped(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HYB"),
            "[Hybrid] added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RTI"),
            "red Tamer-with-inherited added"
        );
        assert_eq!(
            c.players[0].deck.first().map(|x| x.as_str()),
            Some("T-F"),
            "filler to deck bottom"
        );
    }

    // A BLUE Tamer-with-inherited is NOT a "red Tamer card with inherited effects" → not added.
    #[test]
    fn on_play_excludes_blue_inherited_tamer() {
        let reg = Registry::new(vec![&CARD, &HYBRID_D, &BLUE_TAMER_INH, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-010".into()];
        g.players[0].deck = vec!["T-F".into(), "T-BTI".into(), "T-HYB".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let r = drive_grouped(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HYB"),
            "[Hybrid] added (slot 1)"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-BTI"),
            "the blue Tamer is NOT added (wrong colour)"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-BTI"),
            "blue Tamer returned to deck"
        );
    }

    // [Your Turn][OPT]: a Digimon digivolving into a [Hybrid] Digimon gains 1 memory.
    #[test]
    fn digivolve_into_hybrid_gains_memory() {
        let reg = Registry::new(vec![&CARD, &HYBRID_D, &RED3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-010"])); // Bokomon (the observer) on the field
        g.players[0].battle.push(inst(2, &["T-R3"])); // a Lv.3 red source
        g.players[0].hand = vec!["T-HYB".into()]; // a [Hybrid] Lv.4
        g.players[0].deck = vec!["T-R3".into(); 3]; // §8-1-3 draw
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // Digivolve into the Hybrid is cost 0; +1 from the box.
        assert_eq!(
            crate::memory_from(c, 0),
            before + 1,
            "gained 1 memory digivolving into a [Hybrid]"
        );
    }
}
