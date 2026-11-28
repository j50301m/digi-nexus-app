//! ST10-06 Mastemon（マスティモン） — Yellow/Purple Digimon, Lv.6, DP 13000, play cost 13, Mega, [Angel],
//! Vaccine.
//! Digivolve: 5 from a Lv.5 Yellow OR Purple.
//! Effect: [Special Digivolution Condition] [DNA Digivolve] 0 from yellow Lv.5 + purple Lv.5.
//!         Digivolve unsuspended with the 2 specified Digimon stacked on top of each other.
//!         [When Digivolving] Place 1 yellow or purple Digimon card from your trash on top of
//!         your security stack face down. When DNA digivolving, you may search your security
//!         stack for 1 level 5 or lower Digimon card and play it without paying its memory cost.
//!         Then, shuffle your security stack.
//!         [All Turns] When you play another Digimon using an effect, delete 1 of your
//!         opponent's Digimon whose level is less than or equal to the played Digimon's level.
//! Inherited: (none)
//! Security: (none)
//!
//! - DNA digivolve (`dna`, cost 0): the standard `Action::DnaDigivolve` already enters
//!   unsuspended with the two sources stacked (§8-2-2-1-1 / §8-2-2-3), so "Digivolve unsuspended"
//!   needs no extra handling. A printed normal digivolve line (5 from a Lv.5) also exists.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st10_06::DELETE_BY_LEVEL;
use crate::decision::prompt::catalog::st10_06::PLAY_FROM_SEC;
use crate::decision::prompt::catalog::st10_06::SEARCH_SECURITY;
use crate::decision::prompt::catalog::st10_06::TRASH_TO_SEC;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;

    // (1) Place 1 yellow-or-purple Digimon card from trash on top of security (mandatory if any).
    let trash_index = {
        let trash = &ctx.game.trash(p);
        let cands: Vec<(usize, CardId)> = trash
            .iter()
            .enumerate()
            .filter_map(|(i, c)| {
                let d = ctx.registry.get(c)?;
                (d.printed_card_type() == CardType::Digimon
                    && (d.printed_colors().contains(&Color::Yellow)
                        || d.printed_colors().contains(&Color::Purple)))
                .then(|| (i, c.clone()))
            })
            .collect();
        if cands.is_empty() {
            None
        } else {
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let pick = ctx.pick_from_cards_prompt(opts, 1, 1, &TRASH_TO_SEC)?;
            pick.first().and_then(|&j| cands.get(j)).map(|(i, _)| *i)
        }
    };

    let Some(index) = trash_index else {
        return after_placement(ctx);
    };
    let place = vec![Op::ToSecurityFromTrash {
        player: p,
        index,
        top: true,
        face_up: false,
    }];
    // The search reads the stack the placement PRODUCED — the placed card is a candidate because it
    // is really there, not because its slot was predicted (Q1908: the add can be suppressed).
    Ok(Outcome::then_sequence(place, |ctx, _| after_placement(ctx)))
}

fn after_placement(ctx: &Ctx) -> RunResult {
    if matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        search_security(ctx)
    } else {
        Ok(Outcome::Sequence(vec![Op::ShuffleSecurity {
            player: ctx.controller,
        }]))
    }
}

/// The play candidate: a Lv.5-or-lower Digimon card.
fn le5_digimon() -> CardFilter {
    CardFilter::any().card_type(CardType::Digimon).max_level(5)
}

/// (2) When DNA digivolving: 「自分のセキュリティを全て確認して、その中のLv.5以下のデジモンカード
/// 1枚をコストを支払わずに登場できる」. The LOOK is mandatory and happens first — Q2270 (same
/// wording) calls it looking at every card in the stack without revealing them — so the stack may
/// not be peeked at to decide whether to ask, and the gate may only refuse the PLAY. Q734/Q2271:
/// the shuffle happens either way, and `FinishSecurityInspection` is what performs it.
fn search_security(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::InspectSecurity { player: p }],
        move |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Sequence(vec![Op::ShuffleSecurity { player: p }]));
            };
            let Some(index) = ctx.for_play(
                ctx.controller,
                CardZone::Security,
                ctx.pick_inspected_security_card_gated(
                    batch.clone(),
                    le5_digimon(),
                    &SEARCH_SECURITY,
                    &PLAY_FROM_SEC,
                ),
            )?
            else {
                return Ok(Outcome::Sequence(vec![Op::FinishSecurityInspection {
                    batch,
                }]));
            };
            Ok(Outcome::then_sequence(
                vec![Op::PlayInspectedSecurity {
                    batch: batch.clone(),
                    index,
                    trigger_on_play: true,
                    enters_suspended: false,
                }],
                move |_, _| {
                    Ok(Outcome::Sequence(vec![Op::FinishSecurityInspection {
                        batch,
                    }]))
                },
            ))
        },
    ))
}

fn play_punish(ctx: &Ctx) -> RunResult {
    // Q737/Q738: each bound is frozen at entry; one deletion may use any member's bound.
    let level = CardNumber::highest(
        ctx.event
            .effect_plays()
            .filter(|play| {
                play.player == ctx.controller && Some(play.iid.clone()) != ctx.self_iid.clone()
            })
            .filter_map(|play| play.facts.as_ref())
            .map(|facts| facts.level()),
    );
    if !level.exists() {
        return Ok(Outcome::Nothing);
    };
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(level),
        false,
        &DELETE_BY_LEVEL,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST10-06",
    name: "マスティモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Yellow),
            level: Some(5),
        },
        right: DnaSourceSpec {
            color: Some(Color::Purple),
            level: Some(5),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::ANGEL],
    effect_texts: &[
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
                "[When Digivolving] Place 1 yellow or purple Digimon card from your trash on top of your security stack face down. When DNA digivolving, you may search your security stack for 1 level 5 or lower Digimon card and play it without paying its memory cost. Then, shuffle your security stack.",
                "【進化時】自分のトラッシュから、黄か紫のデジモンカード1枚を自分のセキュリティの上に裏向きで置く。ジョグレス進化していたとき、自分のセキュリティを全て確認して、その中のLv.5以下のデジモンカード1枚をコストを支払わずに登場できる。その後、自分のセキュリティをシャッフルする。",
                "【進化時】從我方廢卡區中，將1張黃色或紫色數碼寶貝卡背面朝上放置在我方安全區上。進行合體進化時，確認我方全數安全區卡片，其中1張Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。之後，將我方的安全區卡片洗牌。",
                "【进化时】从我方的废弃区中，将1张黄色或紫色数码宝贝卡牌正面朝下置于我方安防区最上方。当进行了合步进化时，确认我方所有的安防卡牌内容，可以不支付费用登场其中1张等级不高于Lv.5的数码宝贝卡牌。此后，将我方的安防卡牌进行洗牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When you play another Digimon using an effect, delete 1 of your opponent's Digimon whose level is less than or equal to the played Digimon's level.",
                "【お互いのターン】効果で他の自分のデジモンが登場したとき、登場したデジモンのLv.以下の相手のデジモン1体を消滅させる。",
                "【雙方回合】我方其他數碼寶貝因效果而登場時，消滅對方1隻Lv.低於登場數碼寶貝的數碼寶貝。",
                "【双方的回合】当我方的其它数码宝贝因效果登场时，消灭对方1只等级不高于登场数码宝贝的数码宝贝。",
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
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_punish(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static Y5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static P5: CardDef = CardDef {
        number: "T-P5",
        name: "Purple5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A yellow/purple Digimon for the trash → security placement (Lv.6 ⇒ NOT a search candidate).
    static PLACE: CardDef = CardDef {
        number: "T-PLACE",
        name: "Placemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A Lv.5 Digimon sitting in the security stack (a valid search-and-play target).
    static PLAYABLE: CardDef = CardDef {
        number: "T-PLAYABLE",
        name: "Playablemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static L4: CardDef = CardDef {
        number: "T-L4",
        name: "Levelfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static L5: CardDef = CardDef {
        number: "T-L5",
        name: "Levelfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static L6: CardDef = CardDef {
        number: "T-L6",
        name: "Levelsixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A test-only Option that plays the first Digimon in your trash via an effect (free) — to
    // isolate the `[All Turns]` `WhenPlayedByEffect` trigger from the DNA machinery.
    fn summon_from_trash(ctx: &Ctx) -> RunResult {
        let p = ctx.controller;
        let idx = ctx.game.trash(p).iter().position(|c| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::Digimon)
        });
        match idx {
            Some(i) => Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::PlayCardFromZone {
                    player: p,
                    zone: Zone::Trash,
                    index: i,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                },
            ])),
            None => Ok(crate::OutcomeData::Nothing),
        }
    }
    static SUMMON: CardDef = CardDef {
        number: "T-SUMMON",
        name: "Summoner",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| summon_from_trash(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &Y5, &P5, &PLACE, &PLAYABLE, &L4, &L5, &L6, &FILL, &SUMMON,
        ])
    }

    #[test]
    fn normal_digivolve_places_trash_card_to_security_top_no_search() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom for the cost-5 normal digivolve
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["T-Y5"])); // a Lv.5 yellow source
        g.players[0].hand = vec!["ST10-06".into()];
        g.players[0].trash = vec!["T-PLACE".into()]; // sole yellow/purple Digimon ⇒ forced place
        g.players[0].security = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        // Normal digivolve (not DNA) ⇒ no security search; the forced trash placement (sole
        // yellow/purple Digimon) is confirmed via a single-option prompt.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5); // cost 5 (10 → 5)
        assert_eq!(c.players[0].security.len(), 2);
        assert!(c.players[0].security.iter().any(|s| s.card == "T-PLACE"));
        assert!(
            e.events()
                .iter()
                .any(|event| matches!(event, crate::ClientEvent::SecurityShuffled { .. })),
            "normal digivolution still shuffles security"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "T-PLACE"));
    }

    #[test]
    fn dna_digivolve_searches_security_plays_free_and_punishes() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        // DNA sources: a yellow Lv.5 (iid 1) + a purple Lv.5 (iid 2).
        g.players[0].battle.push(stack_of(1, &["T-Y5"]));
        g.players[0].battle.push(stack_of(2, &["T-P5"]));
        g.players[0].hand = vec!["ST10-06".into()];
        g.players[0].trash = vec!["T-PLACE".into()]; // placed to security (Lv.6 ⇒ not searchable)
        g.players[0].security = vec!["T-PLAYABLE".into()]; // the Lv.5 to search out & play free
        g.players[0].deck = vec!["T-FILL".into()]; // §8-2-3 draw
        // Opponent: a Lv.4 (deletable at ≤5) and a Lv.6 (immune at ≤5).
        g.players[1].battle.push(stack_of(10, &["T-L4"]));
        g.players[1].battle.push(stack_of(11, &["T-L6"]));
        let mut e = Engine::new(g, &reg);
        // DNA digivolve → [When Digivolving]: the forced trash place is confirmed first (sole
        // yellow/purple Digimon), then the optional security search pauses on the yes/no.
        assert_eq!(
            e.act(Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        // Yes: the sole Lv.5 candidate (T-PLAYABLE) is the forced play; searched out & played. Its
        // [All Turns] punish then forces the sole ≤Lv.5 opponent target (iid 10).
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        // T-PLAYABLE entered p0's battle area (Lv.5 played for free via the effect).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PLAYABLE"))
        );
        // [All Turns]: playing T-PLAYABLE (Lv.5) deletes a ≤Lv.5 opponent Digimon → the Lv.4 dies,
        // the Lv.6 survives.
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
        // T-PLACE remains in the (shuffled) security stack; T-PLAYABLE left it.
        assert!(c.players[0].security.iter().any(|x| x == "T-PLACE"));
        assert!(!c.players[0].security.iter().any(|x| x == "T-PLAYABLE"));
    }

    /// The prompt sequence this search shows: a widened or narrowed candidate list
    /// reshapes it, which a reactive "answer index 0" test cannot see.
    #[test]
    fn the_dna_search_offers_the_stack_the_placement_produced() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["T-Y5"]));
        g.players[0].battle.push(stack_of(2, &["T-P5"]));
        g.players[0].hand = vec!["ST10-06".into()];
        g.players[0].trash = vec!["T-PLACE".into()];
        g.players[0].security = vec!["T-PLAYABLE".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(stack_of(10, &["T-L4"]));
        g.players[1].battle.push(stack_of(11, &["T-L6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut prompts: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            prompts.push(match &kind {
                DecisionKind::YesNo | DecisionKind::Confirm => "YesNo".to_string(),
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => format!("Cards{options:?} {min}..{max}"),
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    format!("Digimon{options:?} {min}..{max}")
                }
                DecisionKind::ChooseMode { labels, .. } => format!("Mode({})", labels.len()),
                other => format!("{other:?}"),
            });
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            prompts,
            [
                "Cards[\"T-PLACE\"] 1..1",
                "YesNo",
                "Cards[\"T-PLAYABLE\"] 1..1",
                "Digimon[10] 1..1"
            ]
        );
    }

    #[test]
    fn dna_digivolve_may_decline_the_security_search() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["T-Y5"]));
        g.players[0].battle.push(stack_of(2, &["T-P5"]));
        g.players[0].hand = vec!["ST10-06".into()];
        g.players[0].trash = vec!["T-PLACE".into()];
        g.players[0].security = vec!["T-PLAYABLE".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(stack_of(10, &["T-L4"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            }),
            StepResult::AwaitDecision
        );
        // Confirm the forced trash place (sole candidate), then decline the search → nothing is
        // played, so the [All Turns] punish never fires.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert!(
            e.events()
                .iter()
                .any(|event| matches!(event, crate::ClientEvent::SecurityShuffled { player: 0 }))
        );
        let c = e.committed();
        // The trash placement still happened (it precedes the optional search); the searched-out
        // play did NOT, so T-PLAYABLE stays in security and the opponent's Lv.4 survives.
        assert!(c.players[0].security.iter().any(|x| x == "T-PLAYABLE"));
        assert!(c.players[0].security.iter().any(|x| x == "T-PLACE"));
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PLAYABLE"))
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10));
    }

    // 「自分のセキュリティを全て確認して」 is mandatory and comes FIRST. With nothing playable in
    // the stack the player still gets to look at it — peeking at the hidden stack to decide
    // whether to ask would tell them "there is no Lv.5 or lower Digimon in there" for free.
    #[test]
    fn the_look_happens_even_with_nothing_playable_in_the_stack() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["T-Y5"]));
        g.players[0].battle.push(stack_of(2, &["T-P5"]));
        g.players[0].hand = vec!["ST10-06".into()];
        g.players[0].trash = vec!["T-PLACE".into()]; // Lv.6 → placed, but never playable
        g.players[0].security = vec!["T-FILL".into()]; // an Option — no Lv.5-or-lower Digimon
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut inspected: Vec<CardId> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if let Some(view) = &d.prompt.inspection {
                inspected = view.cards.iter().map(|c| c.card.clone()).collect();
            }
            r = match d.kind.selection_kind().clone() {
                // The inspection acknowledgement is an empty pick — nothing was playable.
                DecisionKind::ChooseCards { ref options, .. } if options.is_empty() => {
                    e.answer_choice(Answer::Indices(Vec::new()))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            inspected.len(),
            2,
            "the whole security stack was shown: {inspected:?}"
        );
        assert!(inspected.iter().any(|c| c == "T-PLACE"));
        assert!(inspected.iter().any(|c| c == "T-FILL"));
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 2, "nothing left the stack");
    }

    // Q737 / Q738: the level bound comes from the state WHEN THIS TRIGGERED. Here the effect-played
    // Digimon leaves the battle area before this box resolves; the deletion still happens, bounded
    // by the level it entered with. Reading the board at resolution time finds nothing and does
    // nothing at all.
    #[test]
    fn a_played_digimon_that_already_left_still_sets_the_bound() {
        // Plays the trash Digimon, then immediately returns it to hand — the reactor resolves
        // after both (§15-8-3 pending), with the played Digimon gone.
        static SUMMON_AND_BOUNCE: CardDef = CardDef {
            number: "T-SNB",
            name: "SummonBouncer",
            card_type: CardType::Option,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let p = ctx.controller;
                    let Some(index) = ctx.game.trash(p).iter().position(|c| {
                        ctx.registry
                            .get(c)
                            .is_some_and(|d| d.printed_card_type() == CardType::Digimon)
                    }) else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::PlayCardFromZone {
                            player: p,
                            zone: Zone::Trash,
                            index,
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                            enters_suspended: false,
                        }],
                        move |_, applied| {
                            Ok(crate::OutcomeData::Sequence(
                                applied
                                    .played()
                                    .iter()
                                    .map(|iid| crate::OpData::ReturnToHand { iid: iid.clone() })
                                    .collect(),
                            ))
                        },
                    ))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &L4, &L5, &SUMMON_AND_BOUNCE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["ST10-06"]));
        g.players[0].hand = vec!["T-SNB".into()];
        g.players[0].trash = vec!["T-L4".into()];
        g.players[1].battle.push(stack_of(10, &["T-L4"])); // ≤4 ⇒ deletable
        g.players[1].battle.push(stack_of(11, &["T-L5"])); // 5 > 4 ⇒ survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.4 opponent was deleted although the played Digimon had already left"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "and the bound is still 4 — the Lv.5 survives"
        );
    }

    #[test]
    fn all_turns_fires_on_any_effect_play() {
        // Isolate `WhenPlayedByEffect`: a Summoner option plays a Lv.4 Digimon from trash via an
        // effect while Mastemon is in play ⇒ Mastemon deletes a ≤Lv.4 opponent Digimon.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["ST10-06"])); // Mastemon on the field (purple)
        g.players[0].hand = vec!["T-SUMMON".into()];
        g.players[0].trash = vec!["T-L4".into()]; // the Digimon the Summoner plays
        g.players[1].battle.push(stack_of(10, &["T-L4"])); // ≤4 ⇒ deletable
        g.players[1].battle.push(stack_of(11, &["T-L5"])); // 5 > 4 ⇒ survives
        let mut e = Engine::new(g, &reg);
        // Summoner [Main] plays T-L4 from trash; the sole ≤4 opponent target is confirmed via a
        // single-option prompt.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10)); // Lv.4 deleted
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11)); // Lv.5 survives
    }

    #[test]
    fn normal_play_from_hand_does_not_trigger_all_turns() {
        // A plain play-from-hand is NOT "played using an effect" ⇒ Mastemon does not fire.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["ST10-06"]));
        g.players[0].hand = vec!["T-L4".into()];
        g.players[1].battle.push(stack_of(10, &["T-L4"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        // The opponent's Lv.4 survives — no `WhenPlayedByEffect` from a normal play.
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
    }
}
