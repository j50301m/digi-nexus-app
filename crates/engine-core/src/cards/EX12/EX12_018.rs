//! EX12-018 Siriusmon（シリウスモン） — Digimon (DUAL) / Red·Yellow / Lv.6 / DP 12000 / Cost: D / Mega /
//!   Vaccine / [Light Dragon]/[VB] / DUAL Color: Red / DUAL Cost: 5.
//! Digivolve (standard): Red·Yellow Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[Gammamon] in text or w/[VB] trait: Cost 3
//! [Effect]
//!   ＜Progress＞ ＜Piercing＞ ＜Security A. +1＞
//!   [When Digivolving] [When Attacking] [Once Per Turn] You may place up to 2 Digimon cards with
//!     [Gammamon] in their texts or the [VB] trait from your hand or trash as this Digimon's top
//!     or bottom digivolution cards. If this effect placed, to 1 of your opponent's Digimon, give
//!     -2000 DP until their turn ends for each of this Digimon's digivolution cards.
//! [DUAL Effect]
//!   ＜Use Req. ([VB] trait)＞ (Specified cards let you ignore color requirements.)
//!   [Main] Delete 1 of your opponent's highest DP Digimon. Then, 1 of your Digimon may attack.
//! [DUAL Rule]
//!   ＜Arts Digivolve＞ (Instead of trashing after use, your cards may digivolve into this card
//!   without paying the cost.)
//! [Inherited] / [Security] (none)
//! Q&A: Q6747, Q6748, Q6749, Q6738.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_018::ATK_PICK;
use crate::decision::prompt::catalog::ex12_018::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex12_018::DEL_PICK;
use crate::decision::prompt::catalog::ex12_018::MODE_DV_BOTTOM;
use crate::decision::prompt::catalog::ex12_018::MODE_DV_TOP;
use crate::decision::prompt::catalog::ex12_018::PLACE_PICK;

/// "Digimon cards with [Gammamon] in their texts or the [VB] trait" (Q6747).
fn gammamon_text_or_vb_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex12_018::TEXT_GAMMAMON.matches(&d)
            || crate::card_query::catalog::ex12_018::TRAIT_EXACT_1.matches(&d))
}

fn vb(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex12_018::TRAIT_EXACT_1.matches(&d)
}
fn use_requirement(card: &FieldCard<'_>) -> bool {
    vb(card)
}

/// `[When Digivolving][When Attacking][Once Per Turn]`: place up to 2 Gammamon-text/[VB] Digimon
/// cards from hand/trash as this Digimon's top or bottom digivolution cards; if any placed,
/// -2000 DP × (post-place digivolution-card count) to 1 opponent Digimon until their turn ends.
fn place_then_debuff(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // Candidates from BOTH zones, tagged so the UI shows each card's source.
    let mut options: Vec<CardId> = Vec::new();
    let mut zones: Vec<CardZone> = Vec::new();
    let mut locs: Vec<(bool, usize)> = Vec::new(); // (from_hand, index in that zone)
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(gammamon_text_or_vb_digimon) {
            options.push(c.clone());
            zones.push(CardZone::Hand);
            locs.push((true, i));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(gammamon_text_or_vb_digimon) {
            options.push(c.clone());
            zones.push(CardZone::Trash);
            locs.push((false, i));
        }
    }
    if options.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let picked = ctx.for_ordered_placement(
        ctx.pick_up_to_two_card_actions_prompt(
            &options,
            &zones,
            &[&MODE_DV_TOP, &MODE_DV_BOTTOM],
            &PLACE_PICK,
        ),
        &[],
    )?;
    if picked.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let cards = picked
        .into_iter()
        .map(|(selected, position)| {
            let (from_hand, index) = locs[selected];
            let bottom = position == 1;
            if from_hand {
                UnderCardPlacement::Hand { index, bottom }
            } else {
                UnderCardPlacement::Trash {
                    player: p,
                    index,
                    bottom,
                }
            }
        })
        .collect();
    let ops = Simultaneous::PlaceCardsUnder {
        order: PlacementOrder::Selected,
        host: me.clone(),
        cards,
    }
    .into_ops();
    Ok(Outcome::then_sequence(ops, move |ctx, applied| {
        if applied.count(0) == 0 {
            return Ok(Outcome::Nothing);
        }
        let opps = ctx.all_digimons(Filter::opponent_digimon());
        let Some(target) = ctx
            .pick_from_iids_prompt(opps, 1, 1, &DEBUFF_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: target,
            delta: (-2000i32).saturating_mul(digivolution_card_count(ctx.game, me) as i32),
            duration: until_their_turn_end(ctx),
        }]))
    }))
}

/// DUAL `[Main]`: delete 1 opponent HIGHEST-DP Digimon (mandatory), then 1 of your Digimon may
/// attack (unrestricted target — the BT25-057 `OptionalAttackScope::Any` reading).
fn dual_main(ctx: &Ctx) -> RunResult {
    let mut ops = match delete_one_highest_opponent(
        ctx,
        // Ruling 57 invariant A (§2-5-3 / Q6480 / Q6267): a DP-LESS Digimon has no DP, so it
        // neither sets nor ties the extreme — `NoDP` is not `DP(0)`.
        |c, i| c.dp(&i),
        &DEL_PICK,
    )? {
        Outcome::Sequence(v) => v,
        _ => Vec::new(),
    };
    let yours = ctx.all_digimons(Filter::your_digimon());
    if !yours.is_empty()
        && let Some(attacker) = ctx
            .pick_from_iids_prompt(yours, 0, 1, &ATK_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::OptionalDigimonAttack {
            attacker,
            scope: OptionalAttackScope::Any,
            end_of_turn: false,
        });
    }
    if ops.is_empty() {
        Ok(Outcome::Nothing)
    } else {
        Ok(Outcome::Sequence(ops))
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX12-018",
    name: "シリウスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    traits: &[crate::TypeTrait::LIGHT_DRAGON, crate::TypeTrait::VB],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // SDC [VB] half: Lv.5 w/[VB] trait (no colour gate).
        DigivolveReq {
            traits: &["VB"],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Gammamon] in text: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            in_text: Some(TextToken::Gammamon),
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[
        Property::Progress,
        Property::Piercing,
        Property::SecurityAttack(1),
        Property::ArtsDigivolve,
    ],
    dual: Some(DualSide {
        name: "プラネイトナックル",
        colors: &[Color::Red],
        use_cost: CardNumber::new(5),
        option_effect: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| dual_main(ctx),
        })],
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete 1 of your opponent's highest DP Digimon. Then, 1 of your Digimon may attack.",
                "【メイン】最もDPの高い相手のデジモン1体を消滅させる。その後、自分のデジモン1体でアタックできる。",
                "【主要】消滅對方1隻DP值最高的數碼寶貝。之後，可以使用我方1隻數碼寶貝進行攻擊。《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除。）",
                "【主要】消灭对方1只DP最高的数码宝贝。此后，可以用我方的1只数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] You may place up to 2 Digimon cards with [Gammamon] in their texts or the [VB] trait from your hand or trash as this Digimon's top or bottom digivolution cards. If this effect placed, to 1 of your opponent's Digimon, give -2000 DP until their turn ends for each of this Digimon's digivolution cards.",
                "【進化時】【アタック時】[ターン1回]自分の手札/トラッシュから、「ガンマモン」の記述があるか特徴「VB」を持つデジモンカード2枚までをこのデジモンの進化元の上か下だけに置ける。この効果で置いたなら、相手のターン終了まで、相手のデジモン1体をこのデジモンの進化元1枚ごとに、DP-2000。",
                "【進化時】【攻擊時】［每回合1次］從我方手牌/廢卡區中，可將至多2張有記載「伽馬獸」或擁有「VB」特徵的數碼寶貝卡只放置在此數碼寶貝的進化元上面或下面。若以此效果放置卡片，在對方回合結束前，此數碼寶貝每有1張進化元卡，對方1隻數碼寶貝的DP值-2000。",
                "【进化时】【攻击时】[每回合1次]可以从我方的手牌/废弃区中，将最多2张记述有“伽马兽”或拥有“VB”特征的数码宝贝卡牌仅置于此数码宝贝的进化源最上方或最下方。若通过此效果放置了卡牌，则选择对方的1只数码宝贝，直到对方的回合结束为止，此数码宝贝每持有1张进化源，被选中的数码宝贝DP-2000。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::WhenDigivolvingOrAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| place_then_debuff(ctx),
        },
    )],
    use_requirement: Some(use_requirement),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // A BLUE Lv.5 [VB] source: matches ONLY the SDC [VB] trait line (no line mode pick).
    static SRC: CardDef = CardDef {
        number: "T-SRC18",
        name: "T-SRC18",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::VB],
        ..CardDef::EMPTY
    };
    // [VB] Digimon cards for the hand / trash placements (also DUAL waiver sources).
    static VBH: CardDef = CardDef {
        number: "T-VBH18",
        name: "T-VBH18",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::VB],
        ..CardDef::EMPTY
    };
    static VBT: CardDef = CardDef {
        number: "T-VBT18",
        name: "T-VBT18",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::VB],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL18",
        name: "T-FILL18",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE9: CardDef = CardDef {
        number: "T-FE918",
        name: "T-FE918",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-FE618",
        name: "T-FE618",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX12-018");
        assert!(!(CARD.play_cost).exists());
        assert_eq!(
            CARD.dual
                .as_ref()
                .map_or(CardNumber::ABSENT, |d| d.use_cost),
            5
        );
        assert_eq!(
            CARD.digivolve.len(),
            4,
            "2 standard + the SDC [VB] line + the [Gammamon]-text line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.in_text == Some(TextToken::Gammamon)
                    && r.level == Some(5)
                    && r.cost == 3),
            "the [Gammamon]-in-text SDC half"
        );
        for p in [
            Property::Progress,
            Property::Piercing,
            Property::SecurityAttack(1),
            Property::ArtsDigivolve,
        ] {
            assert!(CARD.properties.contains(&p), "missing {p:?}");
        }
        // The SDC text half binds the Lv.5 bound onto the text alternative (Q6738 family):
        // a Lv.3 Gammamon-text card is NOT a source, a Lv.5 one is.
        static G3: CardDef = CardDef {
            number: "T-G318",
            name: "ガンマモンTest",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static G5: CardDef = CardDef {
            number: "T-G518",
            name: "ガンマモンBig",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        assert!(
            !(G3.level == 5
                && crate::TextRef::test_family(crate::TextFamily::Gammamon).matches(&G3))
        );
        assert!(
            (G5.level == 5
                && crate::TextRef::test_family(crate::TextFamily::Gammamon).matches(&G5))
        );
    }

    // §4-6-2: the printed card reads `Can't play to the field.` above its cost circle (verified on
    // its own image), and the two ways to use a DUAL card are digivolving with the Digimon
    // information or using the Option information. The engine used to hard-play it for the printed
    // cost, and this test asserted that it did.
    #[test]
    fn the_dual_digimon_side_cannot_be_played_to_the_field() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = game();
        g.players[0].hand = vec!["EX12-018".into()];
        g.players[0].deck = vec!["T-FILL18".into(); 2];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::PlayFromHand { player: 0, idx: 0 })),
            "no play is offered for the DUAL card"
        );
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["EX12-018".to_string()]);
        assert_eq!(c.memory, before, "and nothing was paid");
        assert!(c.players[0].battle.is_empty());
    }

    // [When Digivolving]: place one hand card as the TOP dv card and one trash card at the
    // BOTTOM → the debuff is -2000 × 3 (source + the 2 placements) with UntilNextTurn.
    #[test]
    fn digivolving_places_two_and_debuffs_per_dv_card() {
        let reg = Registry::new(vec![&CARD, &SRC, &VBH, &VBT, &FILL, &FOE9, &FOE6]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SRC18"]));
        g.players[0].hand = vec!["EX12-018".into(), "T-VBH18".into()];
        g.players[0].trash = vec!["T-VBT18".into()];
        g.players[0].deck = vec!["T-FILL18".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FE918"]));
        g.players[1].battle.push(inst(11, &["T-FE618"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        let decision = e.decision().expect("placement");
        let DecisionKind::ChooseGrouped { options, zones, .. } = &decision.kind else {
            panic!("source and position must share one grouped choice");
        };
        assert_eq!(options, &["T-VBH18", "T-VBT18", "T-VBH18", "T-VBT18"]);
        assert_eq!(
            zones,
            &[
                CardZone::Hand,
                CardZone::Trash,
                CardZone::Hand,
                CardZone::Trash
            ]
        );
        assert_eq!(decision.prompt.selection_order, vec![0, 1, 2, 3]);
        // Assigning both positions to the same physical card is invalid.
        assert_eq!(
            e.resume(Answer::Indices(vec![0, 2])),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision()
                .expect("still placement")
                .prompt
                .selection_order,
            vec![0, 1, 2, 3]
        );
        // Trash goes to the bottom, hand to the top, in this same submission.
        assert_eq!(
            e.resume(Answer::Indices(vec![3, 0])),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().expect("debuff").kind,
            DecisionKind::ChooseDigimon { .. }
        ));
        assert_eq!(e.resume(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).expect("me");
        assert_eq!(
            me.stack(),
            vec![
                "T-VBT18".to_string(), // trash card → BOTTOM (index 0)
                "T-SRC18".to_string(),
                "T-VBH18".to_string(), // hand card → TOP dv card (below the active top)
                "EX12-018".to_string(),
            ],
            "one placement at each end"
        );
        // 3 dv cards (source + 2 placed) → -6000, surviving into their turn.
        assert_eq!(crate::effective_dp(c, &reg, 10), 9000 - 6000);
        let hit = c.players[1].battle.iter().find(|i| i.iid == 10).expect("t");
        assert!(
            hit.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(-6000))
                    && matches!(b.duration, crate::DurationData::UntilNextTurn)),
            "-2000 × 3 until their turn ends"
        );
        assert_eq!(c.memory, 10 - 3, "the SDC [VB] line costs 3");
    }

    #[test]
    fn one_placement_answer_preserves_reversed_hand_and_trash_copy_order() {
        let agumon = crate::cards::card("EX12-005").expect("real VB Digimon");
        let reg = Registry::new(vec![&CARD, &SRC, agumon, &FILL, &FOE9, &FOE6]);
        for (answer, bottom_slot) in [(vec![1, 0], 1), (vec![3, 2], 0)] {
            let mut g = game();
            g.players[0].battle.push(inst(1, &["T-SRC18"]));
            g.players[0].hand = vec!["EX12-018".into(), "EX12-005".into()];
            g.players[0].trash = vec!["EX12-005".into()];
            g.players[0].deck = vec!["T-FILL18".into(); 3];
            g.players[1].battle.push(inst(10, &["T-FE918"]));
            g.players[1].battle.push(inst(11, &["T-FE618"]));
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                e.decision().expect("placement").kind,
                DecisionKind::ChooseGrouped { .. }
            ));
            let before = serde_json::to_value(e.game()).unwrap();
            let hand_id = before["players"][0]["hand"][0]["identity"]["cid"].clone();
            let trash_id = before["players"][0]["trash"][0]["identity"]["cid"].clone();
            assert!(hand_id.is_number());
            assert!(trash_id.is_number());
            assert_ne!(hand_id, trash_id);
            // Trash then hand is top-to-bottom, for either chosen destination.
            assert_eq!(e.resume(Answer::Indices(answer)), StepResult::AwaitDecision);
            assert!(matches!(
                e.decision().expect("debuff follows placement").kind,
                DecisionKind::ChooseDigimon { .. }
            ));
            let after = serde_json::to_value(e.game()).unwrap();
            let stack = &after["players"][0]["battle"][0]["stack"];
            assert_eq!(stack[bottom_slot]["card"]["identity"]["cid"], hand_id);
            assert_eq!(stack[bottom_slot + 1]["card"]["identity"]["cid"], trash_id);
            assert!(e.game().players[0].trash.is_empty());
            assert!(
                e.game().players[0]
                    .hand
                    .iter()
                    .all(|card| card != "EX12-005")
            );
            assert_eq!(e.resume(Answer::Iids(vec![10])), StepResult::Idle);
            assert_eq!(crate::effective_dp(e.committed(), &reg, 10), 3000);
        }
    }

    #[test]
    fn declining_placement_keeps_sources_and_once_per_turn_available_for_attack() {
        let reg = Registry::new(vec![&CARD, &SRC, &VBH, &VBT, &FILL, &FOE9, &FOE6]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-SRC18"]));
        g.players[0].hand = vec!["EX12-018".into(), "T-VBH18".into()];
        g.players[0].trash = vec!["T-VBT18".into()];
        g.players[0].deck = vec!["T-FILL18".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FE918"]));
        g.players[1].battle.push(inst(11, &["T-FE618"]));
        g.players[1].security = vec!["T-FILL18".into(); 5];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().expect("placement").kind,
            DecisionKind::ChooseGrouped { .. }
        ));
        assert_eq!(e.resume(Answer::Indices(vec![])), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            vec!["T-SRC18", "EX12-018"]
        );
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card == "T-VBH18")
        );
        assert_eq!(e.committed().players[0].trash, vec!["T-VBT18"]);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 10), 9000);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().expect("OPT remains available").kind,
            DecisionKind::ChooseGrouped { .. }
        ));
        // The attack can still pay the same placement and apply its mandatory debuff.
        assert_eq!(
            e.resume(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().expect("debuff").kind,
            DecisionKind::ChooseDigimon { .. }
        ));
        assert_eq!(e.resume(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 10), 5000);
    }

    // DUAL Option side: with NO red/yellow board card, the [VB] waiver still allows the use;
    // the highest-DP opponent Digimon is deleted (unique → forced), attack declined.
    #[test]
    fn dual_use_via_vb_waiver_deletes_highest() {
        let reg = Registry::new(vec![&CARD, &VBT, &FOE9, &FOE6]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-VBT18"])); // BLUE [VB] — the §16-42 waiver source
        g.players[0].hand = vec!["EX12-018".into()];
        g.players[1].battle = vec![inst(10, &["T-FE918"]), inst(11, &["T-FE618"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 6 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])), // decline the attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 5, "the Option side pays the use cost 5");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the unique highest-DP Digimon (9000) was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 6000 bystander survived"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "EX12-018"),
            "no arts source (Lv.4 can't take the Lv.5 lines) → the used card was trashed (§9-1-5)"
        );
    }

    // DUAL [Main] "Then, 1 of your Digimon may attack": accepting the gate drives a real attack.
    #[test]
    fn dual_use_then_your_digimon_may_attack() {
        static SEC: CardDef = CardDef {
            number: "T-SEC18",
            name: "T-SEC18",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &VBT, &FOE6, &SEC]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-VBT18"]));
        g.players[0].hand = vec!["EX12-018".into()];
        g.players[1].battle = vec![inst(10, &["T-FE618"])];
        g.players[1].security = vec![SecCard::down("T-SEC18".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // attack gate
                DecisionKind::ChooseMode { labels, .. } => {
                    // The Any-scope target offer — aim at the player (BT25-057 idiom).
                    let idx = labels
                        .iter()
                        .position(|l| l.en.as_ref() == "player")
                        .unwrap_or(0);
                    e.answer_choice(Answer::Number(idx as i32))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![1])), // the attacker pick
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the chosen Digimon attacked (suspended on declare)"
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
            level: CardNumber::new(5),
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
        g.players[0].hand = vec!["EX12-018".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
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
            Some("EX12-018"),
            "digivolved onto the source"
        );
    }
}
