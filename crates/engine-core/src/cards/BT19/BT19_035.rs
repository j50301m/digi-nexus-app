//! BT19-035 ShootingStarmon（シューティングスターモン） — Digimon / Yellow·Red / Lv.4 / DP 5000 / play 5 / Champion / Data /
//!   [Super Major]·[Xros Heart].
//! Digivolve: Yellow Lv.3: Cost 3 / Red Lv.3: Cost 3 (the two single-colour OR lines of the printed
//!   "Yellow/Red" requirement, §4-24 — NEVER one `&[Yellow,Red]` AND line). PLUS [Special Digivolution
//!   Condition] [Digivolve] Lv.3 w/[Xros Heart] trait: Cost 2.
//! [Effect]
//!   This card is also treated as [Starmons] for DigiXros.
//!   [All Turns] [Once Per Turn] When any of your [Xros Heart] trait Digimon are played, until the end
//!     of your opponent's turn, give 1 of their Digimon ＜Security A. -1＞ and it gets -3000 DP.
//!   [On Deletion] You may place 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your
//!     hand or trash under any of your Tamers.
//! [Inherited] [When Attacking] [Once Per Turn] If this Digimon has the [Xros Heart] trait, 1 of your
//!   opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//! Q&A: Q3089 — another card's DigiXros that lists [Starmons] as a material accepts THIS card (the
//!   treat-as alias). Q3090 — the [All Turns] effect DOES trigger when this card itself is played.
//!
//! - effect[2] inherited `[When Attacking][Once Per Turn]`: when the CARRIER attacks AND its top has
//!   the [Xros Heart] trait, 1 opponent Digimon gets -2000 DP for the turn.
//!
//! References: §7-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_035::ATK_DEBUFF;
use crate::decision::prompt::catalog::bt19_035::PLACE_GATE;
use crate::decision::prompt::catalog::bt19_035::PLACE_PICK;
use crate::decision::prompt::catalog::bt19_035::PLACE_TAMER_PICK;
use crate::decision::prompt::catalog::bt19_035::PLAYED_DEBUFF;

/// A Digimon card with the [Xros Heart] OR [Blue Flare] trait (rule-trait aware).
fn xros_or_blue_flare(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt19_035::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt19_035::TRAIT_EXACT_2.matches(&d))
}

// [All Turns][Once Per Turn]: when YOU play a [Xros Heart] Digimon (incl. this card itself, Q3090),
// 1 opponent Digimon gets ＜Security A. -1＞ AND -3000 DP until the end of the opponent's turn.
fn on_xros_heart_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "any of YOUR … Digimon"
        }
        if !top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| crate::card_query::catalog::bt19_035::TRAIT_EXACT_1.matches(&d))
        {
            return false; // the played Digimon must have the [Xros Heart] trait
        }
        true
    })
}

fn on_xros_heart_played(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &PLAYED_DEBUFF)?
    else {
        return Ok(Outcome::Nothing);
    };
    let dur = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::SecurityAttack(-1),
            duration: dur.clone(),
        },
        Op::ModifyDp {
            iid: target,
            delta: -3000,
            duration: dur,
        },
    ]))
}

/// Where a place-under candidate sits.
enum Source {
    Hand(usize),
    Trash(usize),
}

// [On Deletion]: you may place 1 [Xros Heart]/[Blue Flare] Digimon from hand or trash under a Tamer.
fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let mut cands: Vec<(Source, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(xros_or_blue_flare) {
            cands.push((Source::Hand(i), c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(xros_or_blue_flare) {
            cands.push((Source::Trash(i), c.clone()));
        }
    }
    let tamers: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    if cands.is_empty() || tamers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let zones: Vec<CardZone> = cands
            .iter()
            .map(|(src, _)| match src {
                Source::Hand(_) => CardZone::Hand,
                Source::Trash(_) => CardZone::Trash,
            })
            .collect();
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((selected, tamer)) = ctx.choose_cards_and_host(
            opts,
            zones,
            (1, 1),
            &tamers,
            false,
            &PLACE_PICK,
            &PLACE_TAMER_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&pos) = selected.first() else {
            return Ok(Outcome::Nothing);
        };
        let op = match cands.into_iter().nth(pos) {
            Some((Source::Hand(index), _)) => Op::PlaceUnderTamerFromHand {
                tamer,
                hand_indices: vec![index],
            },
            Some((Source::Trash(trash_index), _)) => Op::PlaceTrashCardUnderTamer {
                player: p,
                trash_index,
                tamer,
            },
            None => return Ok(Outcome::Nothing),
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

// Inherited [When Attacking][Once Per Turn]: if the CARRIER has the [Xros Heart] trait, 1 opponent
// Digimon gets -2000 DP for the turn.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Attacking { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing);
    }
    if !top_card_def(ctx.game, ctx.registry, me)
        .is_some_and(|d| crate::card_query::catalog::bt19_035::TRAIT_EXACT_1.matches(&d))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &ATK_DEBUFF)? {
            Some(t) => Outcome::Sequence(vec![Op::ModifyDp {
                iid: t,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT19-035",
    name: "シューティングスターモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    xros_also_named: &["スターモンズ"],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[Xros Heart] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["クロスハート"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SUPER_MAJOR, crate::TypeTrait::XROS_HEART],
    effect_texts: &[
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
                "[On Deletion] You may place 1 Digimon card with the [Xros Heart] or [Blue Flare] trait from your hand or trash under any of your Tamers.",
                "【消滅時】自分の手札/トラッシュから、特徴に「クロスハート」/「ブルーフレア」を持つデジモンカード1枚を自分のテイマーの下に置ける。",
                "【消滅時】從我方手牌/廢卡區中，可將1張擁有「Xros Heart」/「Blue Flare」特徵的數碼寶貝卡放置在我方馴獸師下面。",
                "【消灭时】可以从我方的手牌/废弃区中，将1张拥有“Xros Heart”/“蓝色闪耀”特征的数码宝贝卡牌置于我方驯兽师的下方。",
            ),
        },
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
                "[When Attacking] [Once Per Turn] If this Digimon has the [Xros Heart] trait, 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]このデジモンが特徴に「クロスハート」を持つなら、ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］若此數碼寶貝擁有「Xros Heart」特徵，在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]若此数码宝贝拥有“Xros Heart”特征，则直到回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [Xros Heart] trait Digimon are played, until the end of your opponent's turn, give 1 of their Digimon ＜Security A. -1＞ and it gets -3000 DP.",
                "【お互いのターン】[ターンに1回]特徴に「クロスハート」を持つ自分のデジモンが登場したとき、相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与え、DP-3000。",
                "【雙方回合】［每回合1次］我方擁有「Xros Heart」特徵的數碼寶貝登場時，在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》、DP值-3000。",
                "【双方的回合】[每回合1次]当我方拥有“Xros Heart”特征的数码宝贝登场时，直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果，且DP-3000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(on_xros_heart_played_trigger)),
                run: |ctx| on_xros_heart_played(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static XH3: CardDef = CardDef {
        number: "T-XH3",
        name: "Xrosrookie",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static PLAIN3: CardDef = CardDef {
        number: "T-PL3",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE_FLARE: CardDef = CardDef {
        number: "T-BF",
        name: "Blueflaremon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// "also treated as [Starmons] FOR DIGIXROS" — the alias rides `xros_also_named`, so a
    /// §7-2 material slot takes this card (Q3089) and a plain name reference does not (BT19-031's
    /// "place 1 [Starmons] from your trash" is the card this used to reach wrongly).
    #[test]
    fn starmons_alias_applies_only_to_digixros() {
        static XROS_HOST: CardDef = CardDef {
            number: "T-XH394",
            name: "Xroshostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            digixros: &[XrosReq {
                materials: &[XrosMaterialSpec {
                    card_type: Some(CardType::Digimon),
                    name: crate::NameRequirement::Exact(&["スターモンズ"]),
                    ..XrosMaterialSpec::EMPTY
                }],
                cost_reduction: 3,
                distinct_numbers: false,
                distinct_names: false,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &XROS_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT19-035"]));
        g.players[0].hand = vec!["T-XH394".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: Vec::new(),
            }),
            "a §7-2 [Starmons] material slot still accepts this card (Q3089)"
        );
        assert!(
            !test_name_is(&CARD, "スターモンズ"),
            "outside DigiXros the card is [ShootingStarmon] only"
        );
        assert!(
            test_name_is(&CARD, "シューティングスターモン"),
            "its own name still matches"
        );
    }

    #[test]
    fn dual_digivolve_lines_are_single_colour() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 3)
        );
        assert!(CARD.digivolve.iter().any(|r| {
            r.colors.is_empty() && r.level == Some(3) && r.cost == 2 && r.traits == ["クロスハート"]
        }));
    }

    // [All Turns]: playing another [Xros Heart] Digimon → 1 opp Digimon gets ＜SecA-1＞ AND -3000 DP.
    #[test]
    fn playing_xros_heart_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &XH3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-035"])); // ShootingStarmon on field
        g.players[0].hand = vec!["T-XH3".into()]; // a [Xros Heart] Digimon to play
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 9, Property::SecurityAttack(-1)),
            "opp got ＜Security A. -1＞"
        );
        assert_eq!(crate::effective_dp(c, &reg, 9), 5000 - 3000, "opp -3000 DP");
    }

    // Playing a non-[Xros Heart] Digimon → no debuff.
    #[test]
    fn playing_non_xros_heart_no_debuff() {
        let reg = Registry::new(vec![&CARD, &PLAIN3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-035"]));
        g.players[0].hand = vec!["T-PL3".into()];
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 9),
            5000,
            "no debuff (not [Xros Heart])"
        );
    }

    // [On Deletion]: place a [Blue Flare] Digimon from hand under the Tamer.
    #[test]
    fn on_deletion_places_blue_flare_from_hand_under_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER, &BLUE_FLARE, &OPP_DELETE]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-035"])); // deletion target
        g.players[0].battle.push(inst(2, &["T-TAM"])); // a Tamer
        g.players[0].hand = vec!["T-BF".into()];
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().expect("selection").kind,
                    );
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-BF"),
            "[Blue Flare] placed under the Tamer"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-BF"),
            "left the hand"
        );
    }

    // Inherited [When Attacking][OPT]: ShootingStarmon buried under a [Xros Heart] carrier → that
    // carrier attacking gives 1 opp Digimon -2000 DP.
    #[test]
    fn inherited_debuffs_when_attacking() {
        // A [Xros Heart] carrier with high DP so it survives the (low) security battle.
        static CARRIER_XH: CardDef = CardDef {
            number: "T-CXH",
            name: "Carrierxros",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::XROS_HEART],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP, &XH3, &CARRIER_XH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-035", "T-CXH"])); // ShootingStarmon buried, carrier top
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        g.players[1].security = vec![SecCard::down("T-XH3".into())]; // DP 3000 < 7000 → attacker survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 9),
            3000,
            "5000 - 2000 from the inherited [When Attacking]"
        );
    }
}
