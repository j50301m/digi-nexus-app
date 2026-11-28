//! BT24-027 Lanamon（ラーナモン） — Digimon / Blue / Lv.4 / DP 5000 / play 5 / Hybrid / Variable /
//!   [Fairy]/[Titan]/[TS].
//! Digivolve: Blue Lv.3: Cost 2.
//!   [Special Digivolution Condition] [Digivolve] [Calmaramon]: Cost 0 (bare-bracket exact name) /
//!     Lv.3 w/[TS] trait: Cost 2.
//! [Effect]
//!   ＜Decode ([Calmaramon])＞
//!   [On Play] [When Digivolving] By placing 1 level 4 or lower blue [TS] trait Digimon card from
//!     your hand as this Digimon's bottom digivolution card, 1 of your blue [TS] trait Digimon can't
//!     be deleted in battle until your opponent's turn ends.
//!   (Rule) Trait: Has [Aquatic] Type.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] If you have 7 or fewer cards in your hand, ＜Draw 1＞.
//! [Security] (none)
//!
//! References: §15-7, §15-7-5, §2-3-1-2, §4-23.

use crate::cards::prelude::*;

static DEC_CALMARAMON: DecodeSpec = DecodeSpec {
    name: Some("カルマーラモン"),
    ..DecodeSpec::EMPTY
};

use crate::decision::prompt::catalog::bt24_027::IMMUNE_PICK;
use crate::decision::prompt::catalog::bt24_027::PLACE_GATE;
use crate::decision::prompt::catalog::bt24_027::PLACE_PICK;

/// "level 4 or lower blue [TS] trait Digimon card" — a place-under cost candidate.
fn is_le4_blue_ts_digimon(d: LiveCard<'_>) -> bool {
    d.is_digimon_card()
        && d.printed_level().matches(|lv| lv <= 4)
        && d.printed_colors().contains(&Color::Blue)
        && crate::card_query::catalog::bt24_027::TRAIT_EXACT_1.matches(&d)
}

/// "1 of your blue [TS] Digimon" — the immunity target pool. Colour + trait is a pure AND, so
/// `Filter` expresses it directly (colour reads EFFECTIVE colours, so a treated-as-blue counts).
fn blue_ts_targets(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(
        Filter::your_digimon()
            .color(Color::Blue)
            .with_trait(&crate::card_query::catalog::bt24_027::TRAIT_EXACT_1),
    )
}

/// `[On Play]`/`[When Digivolving]`: by placing a ≤Lv4 blue [TS] Digimon from hand under this
/// Digimon (bottom), 1 of your blue [TS] Digimon can't be deleted in battle until their turn ends.
static PLACE_THEN_GRANT_IMMUNITY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: is_le4_blue_ts_digimon,
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the pool is read, and chosen from, on the post-cost board.
            let targets = blue_ts_targets(ctx);
            if targets.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(target) = ctx
                .pick_from_iids_prompt(targets, 1, 1, &IMMUNE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::GrantImmunity {
                targets: vec![target],
                immunity: Immunity::DeletionInBattle,
                duration: until_their_turn_end(ctx),
            }]))
        }),
    }),
};

/// Inherited `[When Attacking][OPT]`: if you have 7 or fewer cards in hand, ＜Draw 1＞.
fn inherited_attacking_draw(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Attacking { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing); // "this Digimon" attacking
    }
    let hand_len = ctx.game.hand_len(ctx.controller);
    if hand_len > 7 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-027",
    name: "ラーナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Calmaramon]: Cost 0 (bare-bracket exact name).
        DigivolveReq {
            name_exact: Some("カルマーラモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // Lv.3 w/[TS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            traits: &["TS"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::FAIRY,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    attribute: Attribute::Variable,
    rule_traits: &["水棲型"],
    properties: &[Property::Decode {
        spec: &DEC_CALMARAMON,
    }],
    effect_texts: &[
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
                "[When Attacking] [Once Per Turn] If you have 7 or fewer cards in your hand, ＜Draw 1＞.",
                "【アタック時】[ターンに1回]自分の手札が7枚以下なら、≪1ドロー≫。",
                "【攻擊時】［每回合1次］若我方手牌在7張卡片以下，《1抽》。",
                "【攻击时】[每回合1次]若我方持有的手牌不多于7张，则《抽1张卡》。",
            ),
        },
        EffectText {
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
                "[On Play] [When Digivolving] By placing 1 level 4 or lower blue [TS] trait Digimon card from your hand as this Digimon's bottom digivolution card, 1 of your blue [TS] trait Digimon can't be deleted in battle until your opponent's turn ends.",
                "【登場時】【進化時】自分の手札から、特徴に「TS」を持つ青のLv.4以下のデジモンカード1枚をこのデジモンの進化元の下に置くことで、相手のターン終了まで、特徴に「TS」を持つ青の自分のデジモン1体はバトルで消滅しない。",
                "【登場時】【進化時】從我方手牌中，將1張擁有「TS」特徵藍色Lv.4以下的數碼寶貝卡放置在此數碼寶貝的進化元下面，在對方回合結束前，我方1隻擁有「TS」特徵藍色的數碼寶貝不會在對戰中消滅。",
                "【登场时】【进化时】可从我方的手牌中，将1张拥有“TS”特征且等级不高于Lv.4的蓝色数码宝贝卡牌置于此数码宝贝的进化源最下方，直到对方的回合结束为止，我方1只拥有“TS”特征的蓝色数码宝贝不会因战斗而被消灭。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_GRANT_IMMUNITY_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_GRANT_IMMUNITY_STAGES,
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attacking_draw(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CALMARAMON: CardDef = CardDef {
        number: "T-CALMA",
        name: "カルマーラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::TITAN, crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A ≤Lv4 blue [TS] Digimon — a placeable cost card AND a valid immunity target.
    static BLUETS: CardDef = CardDef {
        number: "T-BTS",
        name: "Bluetsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A red Digimon — not a valid cost card, not a valid immunity target.
    static REDMON: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: place a ≤Lv4 blue [TS] Digimon from hand under Lanamon (bottom); a blue [TS] Digimon
    // (Lanamon itself) then can't be deleted in battle until the opponent's turn ends.
    #[test]
    fn on_play_places_cost_and_grants_battle_immunity() {
        let reg = Registry::new(vec![&CARD, &CALMARAMON, &BLUETS, &REDMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        // Lanamon is played from hand; the placeable blue [TS] Digimon is also in hand.
        g.players[0].hand = vec!["BT24-027".into(), "T-BTS".into()];
        g.players[0].deck = vec!["T-BTS".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut lanamon_iid: Option<crate::Iid> = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if label.as_ref() == Some(&IMMUNE_PICK) {
                        let pick = options.into_iter().next().unwrap_or(0);
                        lanamon_iid = Some(pick);
                        e.answer_choice(Answer::Iids(vec![pick]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![options.into_iter().next().unwrap_or(0)]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Lanamon on the field with the blue [TS] Digimon placed at its stack BOTTOM.
        let lana = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT24-027"))
            .expect("Lanamon on field");
        assert_eq!(
            lana.stack_bottom().map(String::as_str),
            Some("T-BTS"),
            "the ≤Lv4 blue [TS] Digimon was placed as the bottom digivolution card"
        );
        // The picked blue [TS] Digimon can't be deleted in battle.
        let target = lanamon_iid.expect("immunity target chosen");
        assert!(
            crate::collect_modifiers(c, &reg, target)
                .iter()
                .any(|m| matches!(m, Modifier::Immune(Immunity::DeletionInBattle))),
            "the chosen blue [TS] Digimon can't be deleted in battle"
        );
    }

    // Inherited [When Attacking][OPT]: attacking with hand ≤ 7 draws 1.
    #[test]
    fn inherited_draws_on_attack() {
        let reg = Registry::new(vec![&CARD, &BLUETS]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        // Lanamon buried under a Lv5 top so its inherited box is live; the top can attack.
        g.players[0].battle.push(inst(1, &["BT24-027", "T-BTS"]));
        g.players[0].deck = vec!["T-BTS".into(); 5];
        g.players[1].security = vec![SecCard::down("T-BTS".into())];
        // clear summoning sickness so it can attack this turn
        if let Some(i) = g.players[0].battle.last_mut() {
            i.played_this_turn = false;
        }
        let iid = g.players[0].battle[0].iid;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: iid,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-BTS"),
            "the inherited ＜Draw 1＞ added a card to hand"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // Calmaramon into Lanamon places a hand blue [TS] Digimon as the bottom digivolution card and
    // grants a blue [TS] Digimon battle-deletion immunity.
    #[test]
    fn when_digivolving_places_cost_and_grants_battle_immunity() {
        let reg = Registry::new(vec![&CARD, &CALMARAMON, &BLUETS, &REDMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-CALMA"]));
        g.players[0].hand = vec!["BT24-027".into(), "T-BTS".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut lanamon_iid: Option<crate::Iid> = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if label.as_ref() == Some(&IMMUNE_PICK) {
                        let pick = options.into_iter().next().unwrap_or(0);
                        lanamon_iid = Some(pick);
                        e.answer_choice(Answer::Iids(vec![pick]))
                    } else {
                        e.answer_choice(Answer::Iids(vec![options.into_iter().next().unwrap_or(0)]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let lana = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Lanamon on field");
        assert_eq!(
            lana.stack_bottom().map(String::as_str),
            Some("T-BTS"),
            "the ≤Lv4 blue [TS] Digimon was placed as the bottom digivolution card"
        );
        let target = lanamon_iid.expect("immunity target chosen");
        assert!(
            crate::collect_modifiers(c, &reg, target)
                .iter()
                .any(|m| matches!(m, Modifier::Immune(Immunity::DeletionInBattle))),
            "the chosen blue [TS] Digimon can't be deleted in battle"
        );
    }
}
