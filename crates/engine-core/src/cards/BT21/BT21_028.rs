//! BT21-028 Siriusmon（シリウスモン） — Digimon / Red / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Light Dragon]·[Hero].
//! Digivolve: Red Lv.5: Cost 4. [Special Digivolution Condition] [Digivolve] Lv.5 w/[Gammamon] in text
//!   or w/[Hero] trait: Cost 3.
//! [Effect]
//!   ＜Security A. +1＞ ＜Raid＞
//!   [When Digivolving] [When Attacking] By placing 1 Digimon card with [Gammamon] in its text or the
//!     [Hero] trait from your hand as this Digimon's bottom digivolution card, delete 1 of your
//!     opponent's lowest DP Digimon.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q4536, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_028::DELETE_PICK;
use crate::decision::prompt::catalog::bt21_028::PLACE_GATE;
use crate::decision::prompt::catalog::bt21_028::PLACE_PICK;

/// "a Digimon card with [Gammamon] in its text or the [Hero] trait".
fn gammamon_text_or_hero(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt21_028::TEXT_GAMMAMON.matches(&d)
            || crate::card_query::catalog::bt21_028::TRAIT_EXACT_1.matches(&d))
}

/// `[When Digivolving]`/`[When Attacking]`: by placing 1 [Gammamon]-text/[Hero] Digimon from hand as
/// the bottom dv-card, delete 1 of the opponent's lowest-DP Digimon.
static PLACE_THEN_DELETE_STAGES: EffectStage = EffectStage::If {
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
            accept: gammamon_text_or_hero,
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // "delete 1 of your opponent's lowest DP Digimon" — mandatory once the cost is paid.
            // Ruling 57 invariant A (§2-5-3 / Q6480 / Q6267): a DP-LESS Digimon has no DP, so it
            // neither sets nor ties the extreme — and with no DP-bearing opponent there is no
            // lowest DP at all, so nothing is deleted.
            let opps = ctx.all_digimons(Filter::opponent_digimon());
            let min_dp = CardNumber::lowest(opps.iter().map(|iid| ctx.dp(iid)));
            if !min_dp.exists() {
                return Ok(Outcome::Nothing);
            }
            let lowest: Vec<Iid> = opps
                .into_iter()
                .filter(|iid| ctx.dp(iid) == min_dp)
                .collect();
            let Some(target) = ctx
                .pick_from_iids_prompt(lowest, 1, 1, &DELETE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT21-028",
    name: "シリウスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Gammamon] in text: Cost 3 (`in_text`).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            in_text: Some(TextToken::Gammamon),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Hero] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["ヒーロー"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::LIGHT_DRAGON, crate::TypeTrait::HERO],
    properties: &[Property::SecurityAttack(1), Property::Raid],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving] [When Attacking]",
            "【進化時】【アタック時】",
            "【進化時】【攻擊時】",
            "【进化时】【攻击时】",
        )),
        text: PromptText::new(
            "[When Digivolving] [When Attacking] By placing 1 Digimon card with [Gammamon] in its text or the [Hero] trait from your hand as this Digimon's bottom digivolution card, delete 1 of your opponent's lowest DP Digimon.",
            "【進化時】【アタック時】自分の手札から、「ガンマモン」の記述があるか特徴に「ヒーロー」を持つデジモンカード1枚をこのデジモンの進化元の下に置くことで、最もDPの低い相手のデジモン1体を消滅させる。",
            "【進化時】【攻擊時】從我方手牌中，將1張有記載「伽馬獸」或擁有「英雄」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面，並消滅對方1隻DP值最低的數碼寶貝。",
            "【进化时】【攻击时】可从我方的手牌中，将1张记述有“伽马兽”或拥有“HERO”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方，并消灭对方1只DP最低的数码宝贝。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_DELETE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_DELETE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 [Hero] source for the special digivolve line. GREEN (not red) so it matches ONLY the
    // colourless `Lv.5 w/[Hero] trait: Cost 3` line (a red source would also hit the Red Lv.5 cost-4
    // line → two distinct costs → a ChooseMode prompt this test doesn't drive).
    static SRC_HERO5: CardDef = CardDef {
        number: "T-H5",
        name: "Hero5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::HERO],
        ..CardDef::EMPTY
    };
    // A [Gammamon]-named Digimon for the hand cost.
    static GAMMAMON: CardDef = CardDef {
        number: "T-GAM",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: place a hand [Gammamon] under self → delete the lowest-DP opponent.
    #[test]
    fn when_digivolving_places_gammamon_and_deletes_lowest() {
        let reg = Registry::new(vec![&CARD, &SRC_HERO5, &GAMMAMON, &OPP_LOW, &OPP_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-H5"], false)); // Lv.5 [Hero] source
        // hand: Siriusmon (idx 0, the digivolve card) + Gammamon (idx 1, the placement cost).
        g.players[0].hand = vec!["BT21-028".into(), "T-GAM".into()];
        g.players[0].deck = vec!["T-GAM".into(); 3];
        g.players[1].battle.push(inst(10, &["T-LOW"], false)); // 2000 (lowest)
        g.players[1].battle.push(inst(11, &["T-HIGH"], false)); // 11000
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // place the Gammamon
                DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("シリウスモン");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-GAM"),
            "[Gammamon] placed as the bottom dv-card"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 2000-DP (lowest) was deleted"
        );
    }

    // [When Attacking]: same body driven by an actual attack (separate effect slot from [When Digivolving]).
    #[test]
    fn when_attacking_places_gammamon_and_deletes_lowest() {
        let reg = Registry::new(vec![&CARD, &GAMMAMON, &OPP_LOW, &OPP_HIGH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-028"], false));
        g.players[0].hand = vec!["T-GAM".into()]; // placement cost
        g.players[1].battle.push(inst(10, &["T-LOW"], false)); // 2000 (lowest)
        g.players[1].battle.push(inst(11, &["T-HIGH"], false)); // 11000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options == vec![10] => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("シリウスモン");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-GAM"),
            "[Gammamon] placed as the bottom dv-card on attack"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 2000-DP (lowest) was deleted"
        );
    }

    // No eligible hand card → the box is a no-op (the gate is never offered).
    #[test]
    fn no_eligible_hand_card_is_noop() {
        let reg = Registry::new(vec![&CARD, &SRC_HERO5, &OPP_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-H5"], false));
        g.players[0].hand = vec!["BT21-028".into()]; // no [Gammamon]/[Hero] hand cost
        g.players[0].deck = vec!["T-H5".into(); 3];
        g.players[1].battle.push(inst(10, &["T-LOW"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no placement → no delete"
        );
    }
}
