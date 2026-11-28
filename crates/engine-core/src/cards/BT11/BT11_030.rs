//! BT11-030 MetalGreymon + Cyber Launcher（メタルグレイモン+サイバーランチャー） — Blue Digimon, Lv.5, DP 8000, play cost 8, Ultimate,
//! Virus, [Enhancement]/[Blue Flare].
//! Digivolve: Blue Lv.4: Cost 4 / Blue Lv.5: Cost 2.
//! (Rule) Name: also treated as [MetalGreymon] and [Cyberdramon].
//! Effect: ＜Armor Purge＞
//!         [On Play][When Digivolving] You may place 1 Digimon card with [Blue Flare] in its traits
//!           from your hand, or from under your Tamers, under this Digimon as its bottom digivolution
//!           card. Then, return 1 of your opponent's level 3 Digimon to the bottom of its owner's
//!           deck. If [Cyberdramon] is in this Digimon's digivolution cards, return 1 of your
//!           opponent's level 4 or lower Digimon to the bottom of its owner's deck.
//! Special Play Condition: DigiXros -2: [MetalGreymon] × [Cyberdramon].
//! Inherited: (none)
//! Security: (none)
//!
//! - digixros (W5): DigiXros -2 over two name slots [MetalGreymon] × [Cyberdramon].
//!
//! References: Q2068, Q2069.

use crate::card_query::catalog::bt11_030 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_030::PLACE_GATE;
use crate::decision::prompt::catalog::bt11_030::PLACE_PICK;
use crate::decision::prompt::catalog::bt11_030::RETURN_LV3_PICK;
use crate::decision::prompt::catalog::bt11_030::RETURN_LV4_PICK;

/// "a Digimon card with [Blue Flare] in its traits" (rule-trait aware).
fn blue_flare_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt11_030::TRAIT_EXACT_1.matches(&d)
}

/// Whether `me`'s digivolution cards (the under-cards below the top) include one named [Cyberdramon]
/// (alias-aware via `name_is`, so a copy of THIS card — `also_named` [Cyberdramon] — counts, Q2069).
fn cyberdramon_under(ctx: &Ctx, me: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&me) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .map(|(_, d)| d)
        .any(|d| query::NAME_EXACT_CYBERDRAMON.matches(&d))
}

fn on_play_or_digivolve(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let ops =
        gated_place_under_as_digivolution(ctx, me, blue_flare_digimon, &PLACE_GATE, &PLACE_PICK)?;
    if ops.is_empty() {
        return return_level_three(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        return_level_three(ctx)
    }))
}

fn return_level_three(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &RETURN_LV3_PICK,
    )?
    else {
        return return_with_cyberdramon(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ReturnToDeckBottom { iid: t, top: false }],
        |ctx, _| return_with_cyberdramon(ctx),
    ))
}

fn return_with_cyberdramon(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if cyberdramon_under(ctx, me)
        && let Some(t) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(4),
            false,
            &RETURN_LV4_PICK,
        )?
    {
        return Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
            iid: t,
            top: false,
        }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "BT11-030",
    name: "メタルグレイモン+サイバーランチャー",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    also_named: &["メタルグレイモン", "サイバードラモン"],
    properties: &[Property::ArmorPurge],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ENHANCEMENT, crate::TypeTrait::BLUE_FLARE],
    // DigiXros -2: [MetalGreymon] × [Cyberdramon] (two name slots, each max 1).
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["メタルグレイモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["サイバードラモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-r0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] You may place 1 Digimon card with [Blue Flare] in its traits from your hand, or from under your Tamers, under this Digimon as its bottom digivolution card. Then, return 1 of your opponent's level 3 Digimon to the bottom of its owner's deck. If [Cyberdramon] is in this Digimon's digivolution cards, return 1 of your opponent's level 4 or lower Digimon to the bottom of its owner's deck.",
            "【登場時】【進化時】自分の手札かテイマーの下から、特徴に「ブルーフレア」を持つデジモンカード1枚をこのデジモンの進化元の下に置ける。その後、Lv.3の相手のデジモン1体をデッキの下に戻す。このデジモンの進化元に「サイバードラモン」があるとき、Lv.4以下の相手のデジモン1体をデッキの下に戻す。",
            "【登場時】【進化時】從我方手牌中或馴獸師下面，可將1張擁有「Blue Flare」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面。之後，將對方1隻Lv.3的數碼寶貝放回卡組下面。此數碼寶貝的進化元中有「電子龍獸」時，將對方1隻Lv.4以下的數碼寶貝放回卡組下面。",
            "【登场时】【进化时】可以从我方的手牌或驯兽师下方，将1张拥有“蓝色闪耀”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方。此后，将对方1只Lv.3的数码宝贝放回到其卡组最下方。当此数码宝贝的进化源中存在“电子龙兽”时，将对方1只等级不高于Lv.4的数码宝贝放回到其卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlayOrDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_or_digivolve(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static METALGREYMON: CardDef = CardDef {
        number: "T-MG",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static CYBERDRAMON: CardDef = CardDef {
        number: "T-CD",
        name: "サイバードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "グレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn rule_name_alias_keyword_and_digixros_shape() {
        assert!(test_name_is(&CARD, "メタルグレイモン"));
        assert!(test_name_is(&CARD, "サイバードラモン"));
        assert!(CARD.properties.contains(&Property::ArmorPurge));
        assert_eq!(CARD.digixros.len(), 1);
        assert_eq!(CARD.digixros[0].cost_reduction, 2);
        assert_eq!(CARD.digixros[0].materials.len(), 2);
        assert_eq!(CARD.digivolve.len(), 2);
    }

    // [When Digivolving] WITHOUT [Cyberdramon] in the stack: place a [Blue Flare] then return ONLY a
    // level-3 opponent (no level-4 return).
    #[test]
    fn digivolve_places_blue_flare_returns_lv3_only() {
        let reg = Registry::new(vec![&CARD, &METALGREYMON, &LV3, &LV4, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 1;
        // a Greymon base (iid 1) that digivolves into MetalGreymon + Cyber Launcher.
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT11-030".into(), "T-MG".into()];
        g.players[1].battle.push(inst(10, &["T-L3"]));
        g.players[1].battle.push(inst(11, &["T-L4"]));
        g.players[0].deck = vec!["T-BASE".into()]; // digivolve draw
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // place the MetalGreymon
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "level-3 opponent returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "level-4 stays (no Cyberdramon)"
        );
        // "to the bottom of ITS OWNER's deck" — T-L3 is owned by player 1, so it returns to p1's deck.
        assert!(
            c.players[1]
                .deck
                .iter()
                .any(|card| card.number() == &"T-L3".to_string()),
            "returned to its owner's deck bottom"
        );
    }

    // [Cyberdramon] in the digivolution cards (a buried Cyberdramon) → ALSO return a level-4 opponent.
    #[test]
    fn cyberdramon_in_stack_returns_lv4_too() {
        let reg = Registry::new(vec![&CARD, &CYBERDRAMON, &LV3, &LV4, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 1;
        // base stack already carries a Cyberdramon under it (the digivolution cards).
        g.players[0].battle.push(inst(1, &["T-CD", "T-BASE"]));
        g.players[0].hand = vec!["BT11-030".into()];
        g.players[1].battle.push(inst(10, &["T-L3"]));
        g.players[1].battle.push(inst(11, &["T-L4"]));
        g.players[0].deck = vec!["T-BASE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if e.decision().unwrap().prompt.label.as_ref() == Some(&RETURN_LV4_PICK) {
                assert!(
                    e.game().players[1].battle.iter().all(|i| i.iid != 10),
                    "the first return lands before the second target is chosen"
                );
                assert!(e.game().players[1].deck.iter().any(|c| c == LV3.number));
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // skip the optional place
                DecisionKind::ChooseDigimon { options, .. } => {
                    // first prompt = level-3 (only iid 10 eligible); second = level-4-or-lower.
                    if options.contains(&10) && !options.contains(&11) {
                        e.answer_choice(Answer::Iids(vec![10]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![11]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "level-3 returned"
        );
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 11),
            "level-4 also returned (Cyberdramon)"
        );
    }
}
