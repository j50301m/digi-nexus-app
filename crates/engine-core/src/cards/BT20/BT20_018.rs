//! BT20-018 Ouryumon（オウリュウモン） — Digimon / Red·Black / Lv.6 / DP 11000 / play 12 / Mega / Vaccine /
//!   [Beast Dragon]·[X Antibody]·[Chronicle].
//! Digivolve: Red Lv.5: Cost 3 / Black Lv.5: Cost 3 (an OR — a red OR a black Lv.5 source).
//! [Effect]
//!   ＜Piercing＞
//!   [On Play] [When Digivolving] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, if during an
//!     attack, 1 of your Digimon in the breeding area may digivolve into a level 6 or lower [Chronicle]
//!     trait Digimon card in the hand or trash without paying the cost.
//!   [All Turns] [Once per Turn] When security stacks are removed from, delete 1 of your opponent's
//!     Digimon with the lowest DP.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] If this Digimon is [Alphamon: Ouryuken], trash your opponent's
//!     top security card.
//! [Security] (none)
//! Q&A: Q4300 — the digivolve performed by this card's [On Play]/[When Digivolving] does NOT trigger the
//!   digivolving breeding Digimon's own [When Digivolving] effect. Q4716 — if an opponent's Digimon is
//!   attacking and another effect digivolves one of your Digimon into this card, that DOES meet the "if
//!   during an attack" condition. Q4301 — [Security] effects take precedence over "when a card is
//!   removed from [...] security stack" effects on a simultaneous security check.

use crate::card_query::catalog::bt20_018 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_018::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt20_018::DELETE_LOWEST_DP;

use crate::decision::prompt::catalog::bt20_018::BREED_DIGIV_PICK;

/// The breeding-digivolve candidate: a ≤Lv.6 Digimon card with the [Chronicle] trait.
fn chronicle_le6_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 6)
        && crate::card_query::catalog::bt20_018::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: ＜De-Digivolve 2＞ 1 opponent Digimon, then (if during an attack)
/// the breeding Digimon may digivolve into a ≤Lv.6 [Chronicle] from hand/trash free (M7 widening).
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        ops.push(Op::DeDigivolve {
            iid: target,
            max: 2,
        });
    }
    if ops.is_empty() {
        digivolve_breeding_during_attack(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            digivolve_breeding_during_attack(ctx)
        }))
    }
}

fn digivolve_breeding_during_attack(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if ctx.game.current_attack().is_some() {
        breeding_digivolve_free_step(
            ctx,
            &mut ops,
            &[Zone::Hand, Zone::Trash],
            chronicle_le6_digimon,
            &BREED_DIGIV_PICK,
            &crate::effect_evolution::catalog::bt20_018::RESPECT,
        )?;
    }
    Ok(Outcome::Sequence(ops))
}

/// `[All Turns][Once per Turn]` `When::WhenSecurityRemoved`: when security stacks are removed from,
/// delete 1 opponent Digimon with the lowest effective DP.
fn on_security_removed(ctx: &Ctx) -> RunResult {
    let Event::SecurityRemoved { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "the lowest DP" reads CURRENT effective DP (§2-5). A single lowest is taken automatically; a tie
    // is a labeled pick (ST20-11 idiom).
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let min_dp = CardNumber::lowest(opps.iter().map(|iid| ctx.dp(iid)));
    if !min_dp.exists() {
        return Ok(Outcome::Nothing); // no opponent Digimon → skip
    }
    let ties: Vec<Iid> = opps
        .into_iter()
        .filter(|iid| ctx.dp(iid) == min_dp)
        .collect();
    if ties.len() == 1 {
        return Ok(match ties.first() {
            Some(only) => Outcome::Sequence(vec![Op::Delete { iid: only.clone() }]),
            None => Outcome::Nothing,
        });
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(ties, 1, 1, &DELETE_LOWEST_DP)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

/// Inherited `[When Attacking][Once Per Turn]`: if the carrier is [Alphamon: Ouryuken], trash the
/// opponent's top security card.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let is_alphamon_ouryuken = top_card_def(ctx.game, ctx.registry, me)
        .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1));
    if !is_alphamon_ouryuken {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-018",
    name: "オウリュウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // Dual colour = two single-colour OR lines (§4-24), NOT a single Red+Black AND source.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST_DRAGON,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::CHRONICLE,
    ],
    properties: &[Property::Piercing],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, if during an attack, 1 of your Digimon in the breeding area may digivolve into a level 6 or lower [Chronicle] trait Digimon card in the hand or trash without paying the cost.",
                "【登場時】【進化時】相手のデジモン1体を≪退化2≫。その後、アタック中なら、育成エリアの自分のデジモン1体を手札/トラッシュの特徴に「クロニクル」を持つLv.6以下のデジモンカードにコストを支払わずに進化できる。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化2》。之後，若在攻擊中，我方1隻育成區的數碼寶貝不需耗費消耗值即可進化成手牌/廢卡區中擁有「編年史」特徵Lv.6以下的數碼寶貝卡。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化2》。此后，若在攻击中，则可以不支付费用将我方养成区中的1只数码宝贝进化成手牌/废弃区中拥有“Chronicle”特征且等级不高于Lv.6的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If this Digimon is [Alphamon: Ouryuken], trash your opponent's top security card.",
                "【アタック時】[ターンに1回]このデジモンが「アルファモン：王竜剣」なら、相手のセキュリティを上から1枚破棄する。",
                "【攻擊時】［每回合1次］若此數碼寶貝是「阿爾法獸：王龍劍」，從對方安全區最上面廢除1張卡片。",
                "【攻击时】[每回合1次]若此数码宝贝为“阿尔法兽：王龙剑”，则丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once per Turn] When security stacks are removed from, delete 1 of your opponent's Digimon with the lowest DP.",
                "【お互いのターン】[ターンに1回]セキュリティが減ったとき、最もDPの低い相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］安全區卡片減少時，消滅對方1隻DP值最低的數碼寶貝。",
                "【双方的回合】[每回合1次]当安防卡牌减少时，消灭对方1只DP最低的数码宝贝。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_security_removed(ctx),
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

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An over-digivolved opponent Digimon (3 cards) to verify ＜De-Digivolve 2＞ trims 2 from the top.
    static OPP_TOP: CardDef = CardDef {
        number: "T-OPPT",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-OHI",
        name: "OppHighmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-OLO",
        name: "OppLowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A p1 Option whose [Main] trashes the TOP of p1's OWN security (drives WhenSecurityRemoved).
    static SEC_TRASHER: CardDef = CardDef {
        number: "T-STR",
        name: "SecTrasher",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: ctx.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 10;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn piercing_dual_lines_and_xantibody() {
        assert!(
            CARD.properties.contains(&Property::Piercing),
            "printed ＜Piercing＞"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "two single-colour OR lines"
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "X-Antibody HYPHEN canonical"
        );
    }

    // box1 [When Digivolving] (same body as box0 [On Play]): ＜De-Digivolve 2＞ trims the opponent
    // stack from 3 cards (top 2 removed, floored at Lv.3), via a real digivolve.
    #[test]
    fn when_digivolving_de_digivolves_2() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_BASE, &OPP_TOP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT20-018".into()];
        g.players[0].deck = vec!["T-SRC5".into()];
        // Opponent Digimon with 3 cards (base Lv.3 + two higher) — ＜De-Digivolve 2＞ trims 2 from the top.
        g.players[1]
            .battle
            .push(inst(10, &["T-OPP3", "T-OPPT", "T-OPPT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                // Resolve pending effects in order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel.
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp still alive");
        assert_eq!(
            opp.stack(),
            vec!["T-OPP3".to_string()],
            "＜De-Digivolve 2＞ trimmed the top 2 cards"
        );
    }

    // box0 [On Play]: ＜De-Digivolve 2＞ 1 opponent Digimon, via a real play.
    #[test]
    fn on_play_de_digivolves_2() {
        let reg = Registry::new(vec![&CARD, &OPP_BASE, &OPP_TOP]);
        let mut g = base();
        g.players[0].hand = vec!["BT20-018".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-OPP3", "T-OPPT", "T-OPPT"]));
        g.players[1].deck = vec!["T-OPP3".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel.
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp still alive");
        assert_eq!(
            opp.stack(),
            vec!["T-OPP3".to_string()],
            "＜De-Digivolve 2＞ trimmed the top 2 cards"
        );
    }

    // box3 inherited [When Attacking][OPT]: the carrier is [Alphamon: Ouryuken] → trash the
    // opponent's top security card. `ActiveAt::Inherited` boxes are dormant while the card is the top
    // of its own stack, so bury BT20-018 under an [Alphamon: Ouryuken]-named carrier.
    #[test]
    fn inherited_when_attacking_trashes_opp_security_top_as_ouryuken() {
        static OURYUKEN: CardDef = CardDef {
            number: "T-OURY",
            name: "アルファモン：王竜剣",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            play_cost: CardNumber::new(15),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OURYUKEN, &OPP_BASE]);
        let mut g = base();
        let mut atk = inst(1, &["BT20-018", "T-OURY"]);
        atk.entered_turn = 0; // not freshly played → may attack
        g.players[0].battle.push(atk);
        g.players[1].security = vec!["T-OPP3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                // §16-12: declare the full peel.
                Some(DecisionKind::ChooseNumber { max, .. }) => {
                    e.answer_choice(Answer::Number(max))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            e.committed().players[1].security.is_empty(),
            "the opponent's top security card was trashed by the [Alphamon: Ouryuken] carrier"
        );
    }

    // [All Turns][OPT]: a security removal → delete the LOWEST-DP opponent Digimon (the 12000 survives).
    #[test]
    fn security_removed_deletes_lowest_dp() {
        let reg = Registry::new(vec![&CARD, &OPP_BASE, &OPP_LOW, &OPP_HIGH, &SEC_TRASHER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT20-018"])); // the reactor
        g.players[0].battle.push(inst(2, &["T-STR"])); // the [Main] that trashes p0's own security
        g.players[0].security = vec!["T-OPP3".into()]; // a card to remove
        g.players[1].battle.push(inst(10, &["T-OLO"])); // 4000 → lowest
        g.players[1].battle.push(inst(11, &["T-OHI"])); // 12000 → survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                // single lowest auto-takes (no pick)
                // §16-12: declare the full peel.
                Some(DecisionKind::ChooseNumber { max, .. }) => {
                    e.answer_choice(Answer::Number(max))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 4000 (lowest) was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 12000 survives"
        );
    }

    // Inherited [When Attacking][OPT] is registered as an `ActiveAt::Inherited` `When::WhenAttacking`
    // box (the [Alphamon: Ouryuken]-name gate lives in its body — `name_is`, alias-aware).
    #[test]
    fn inherited_when_attacking_box_registered() {
        assert!(
            CARD.effects.iter().any(|e| e.when == When::WhenAttacking
                && e.active_at == ActiveAt::Inherited
                && (e.uses_per_turn == 1)),
            "inherited [When Attacking][OPT] box present"
        );
        // The body's gate is exact-name [Alphamon: Ouryuken] — a non-matching carrier name fails it.
        assert!(!crate::test_name_is(&SRC5, "アルファモン：王竜剣"));
    }
    #[test]
    fn first_step_finishes_before_optional_breeding_digivolution() {
        static BREED3: CardDef = CardDef {
            number: "T-BR3",
            name: "Breeding3",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            ..CardDef::EMPTY
        };
        static CHRONICLE4: CardDef = CardDef {
            number: "T-CH4",
            name: "Chronicle4",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            traits: &[crate::TypeTrait::CHRONICLE],
            digivolve: &[DigivolveReq {
                colors: &[Color::Black],
                level: Some(3),
                cost: 2,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &SRC5,
            &OPP_BASE,
            &OPP_TOP,
            &BREED3,
            &CHRONICLE4,
        ]);
        for has_first_step in [false, true] {
            for (from_trash, accept) in [(false, false), (false, true), (true, false), (true, true)]
            {
                let mut g = base();
                g.players[0].battle.push(inst(1, &["T-SRC5"]));
                g.players[0].breeding.push(inst(9, &["T-BR3"]));
                g.players[0].hand = vec!["BT20-018".into()];
                if from_trash {
                    g.players[0].trash = vec!["T-SRC5".into(), "T-CH4".into()];
                } else {
                    g.players[0].hand.push("T-CH4".into());
                }
                g.players[0].deck = vec!["T-SRC5".into(); 2];
                g.players[1].battle.push(inst(
                    10,
                    if has_first_step {
                        &["T-OPP3", "T-OPPT", "T-OPPT"]
                    } else {
                        &["T-OPP3"]
                    },
                ));
                // Synthetic open attack window isolates this continuation from the attack driver.
                g.current_attack = Some(crate::AttackState::declared(
                    1,
                    99,
                    crate::AttackTargetData::Player,
                ));
                let mut e = Engine::new(g, &reg);
                let mut r = e.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                });
                let mut saw_gate = false;
                for _ in 0..30 {
                    if r != StepResult::AwaitDecision {
                        break;
                    }
                    r = match e.decision().unwrap().kind.selection_kind().clone() {
                        DecisionKind::ChooseDigimon { .. } => {
                            e.answer_choice(Answer::Iids(vec![10]))
                        }
                        DecisionKind::ChooseNumber { max, .. } => {
                            e.answer_choice(Answer::Number(max))
                        }
                        DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                        DecisionKind::ChoosePendingEffect { options } => {
                            e.answer_choice(Answer::Number(options.len() as i32))
                        }
                        DecisionKind::ChooseCards {
                            options,
                            zones,
                            min: 0,
                            ..
                        } => {
                            saw_gate = true;
                            assert_eq!(
                                e.game().players[1]
                                    .battle
                                    .iter()
                                    .find(|i| i.iid == 10)
                                    .unwrap()
                                    .stack(),
                                vec!["T-OPP3".to_string()]
                            );
                            assert_eq!(
                                e.game().players[0].breeding[0].stack(),
                                vec!["T-BR3".to_string()]
                            );

                            assert_eq!(options, ["T-CH4"]);
                            assert!(
                                zones.is_empty(),
                                "single-source candidates need no disambiguation tag"
                            );
                            assert_eq!(
                                e.game().players[0]
                                    .hand
                                    .iter()
                                    .any(|card| card.number() == "T-CH4"),
                                !from_trash
                            );
                            assert_eq!(
                                e.game().players[0]
                                    .trash
                                    .iter()
                                    .any(|card| card.number() == "T-CH4"),
                                from_trash
                            );
                            e = Engine::restore(e.snapshot(), &reg);
                            e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                        }
                        other => panic!("unexpected decision {other:?}"),
                    };
                }
                assert_eq!(r, StepResult::Idle);
                assert!(saw_gate);
                assert_eq!(
                    e.committed().players[0]
                        .hand
                        .iter()
                        .any(|card| card.number() == "T-CH4"),
                    !from_trash && !accept
                );
                assert_eq!(
                    e.committed().players[0]
                        .trash
                        .iter()
                        .any(|card| card.number() == "T-CH4"),
                    from_trash && !accept
                );
                assert_eq!(
                    e.committed().players[0].breeding[0]
                        .stack()
                        .last()
                        .map(String::as_str),
                    Some(if accept { "T-CH4" } else { "T-BR3" })
                );
            }
        }
    }
}
