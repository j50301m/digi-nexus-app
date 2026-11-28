//! BT21-093 Raging Serpentine（レイジングサーペンタイン） — Option / Red / play cost 8 / [LIBERATOR].
//! [Effect]
//!   When this card would be used, if your opponent has 3 or fewer security cards, reduce the use
//!     cost by 4.
//!   [Main] Delete 1 of your opponent's highest DP Digimon. Then, place this card in the battle area.
//!   [All Turns] When your opponent's security stack is removed from, ＜Delay＞.
//!     ・1 of your [Reptile] or [Dragonkin] trait Digimon may digivolve into a [Reptile] or
//!       [Dragonkin] trait Digimon card in the hand without paying the cost.
//! [Inherited] (none)
//! [Security] [Security] Delete 1 of your opponent's Digimon with the highest DP.
//! Q&A: Q4608 — on a simultaneous security check, [Security] effects activate first (this card's own
//!   [Security] box, if revealed), then the turn player's other triggers; this ＜Delay＞ is a
//!   "when a card is removed from security" trigger (pending, not immediate).
//!
//! - effect[3] `[Security]`: delete 1 of the opponent's highest-DP Digimon.
//!
//! References: §15-7-5, §16-17, §16-26.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_093::DELAY_GATE;
use crate::decision::prompt::catalog::bt21_093::DELETE_HIGHEST_DP;
use crate::decision::prompt::catalog::bt21_093::SOURCE_PICK;
use crate::decision::prompt::catalog::bt21_093::TARGET_PICK;

/// "[Reptile] or [Dragonkin] trait" on a bare `&CardDef`.
fn reptile_or_dragonkin(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt21_093::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt21_093::TRAIT_EXACT_2.matches(&d)
}

/// The distinct hand [Reptile]/[Dragonkin] Digimon cards the ＜Delay＞ could take `source` into.
fn delay_targets(ctx: &Ctx, source: Iid) -> Vec<usize> {
    let mut v: Vec<usize> = Vec::new();
    for i in ctx.blast_digivolve_candidates(&source, CardZone::Hand, &|d| {
        d.printed_card_type() == CardType::Digimon && reptile_or_dragonkin(&d)
    }) {
        v.push(i);
    }
    v
}

/// Your [Reptile]/[Dragonkin] Digimon with at least one such hand target.
fn delay_sources(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| reptile_or_dragonkin(&d))
        })
        .filter(|iid| !delay_targets(ctx, iid.clone()).is_empty())
        .collect()
}

/// Shared "delete 1 of your opponent's highest-DP Digimon" ([Main] + [Security]).
fn delete_highest_dp(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let max = CardNumber::highest(opps.iter().map(|i| ctx.dp(i)));
    if !max.exists() {
        return Ok(Outcome::Nothing); // no opponent Digimon to delete
    }
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_dp(max),
        false,
        &DELETE_HIGHEST_DP,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

/// `When::WouldBeUsed`: automatic −4 use cost while the opponent has ≤3 security cards.
fn would_be_used(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let sec = ctx.game.security_len(opp);
    if sec > 3 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceUseCost(4)))
}

fn main_delete_then_place(ctx: &Ctx) -> RunResult {
    let mut ops = match delete_highest_dp(ctx)? {
        Outcome::Sequence(v) => v,
        _ => Vec::new(),
    };
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// `[All Turns]` ＜Delay＞ on `When::WhenSecurityRemoved`: when the OPPONENT's security is removed
/// from, trash this Option and free-digivolve a [Reptile]/[Dragonkin] source into a hand match.
const DELAY_FREE_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
            return false;
        };
        if !players.contains(&(1 - ctx.controller)) {
            return false; // "your OPPONENT's security stack is removed from"
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞: can't activate the turn this Option entered the battle area.
        if ctx
            .game
            .instance(&me)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // §16-17's trash cost is always payable; §15-7-5 leaves the source/target pool to the continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-8-3-7: source and target are chosen on the board the cost left behind.
            let Some(source) = ctx
                .pick_from_iids_prompt(delay_sources(ctx), 1, 1, &SOURCE_PICK)?
                .into_iter()
                .next()
            else {
                return Ok(Outcome::Nothing);
            };
            let cands: Vec<usize> = delay_targets(ctx, source.clone());
            if cands.is_empty() {
                return Ok(Outcome::Nothing); // the ＜Delay＞ trash is the cost above, already applied
            }
            let Some(&pos) = ctx
                .pick_from_cards_prompt(
                    cands
                        .iter()
                        .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                        .collect(),
                    1,
                    1,
                    &TARGET_PICK,
                )?
                .first()
            else {
                return Ok(Outcome::Nothing); // the ＜Delay＞ trash is the cost above, already applied
            };
            let Some(into) = cands.get(pos).cloned() else {
                return Ok(Outcome::Nothing); // the ＜Delay＞ trash is the cost above, already applied
            };

            Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
                target: source,
                hand_index: into,
                payment: Payment::WithoutPaying,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT21-093",
    name: "レイジングサーペンタイン",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(8),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Delete 1 of your opponent's Digimon with the highest DP.",
                "【セキュリティ】最もDPの高い相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻DP值最高的數碼寶貝。",
                "【安防】消灭对方1只DP最高的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete 1 of your opponent's highest DP Digimon. Then, place this card in the battle area.",
                "【メイン】最もDPの高い相手のデジモン1体を消滅させる。その後、このカードをバトルエリアに置く。",
                "【主要】消滅對方1隻DP值最高的數碼寶貝。之後，將這張卡片放置在戰鬥區。",
                "【主要】消灭对方1只DP最高的数码宝贝。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When your opponent's security stack is removed from, ＜Delay＞.・1 of your [Reptile] or [Dragonkin] trait Digimon may digivolve into a [Reptile] or [Dragonkin] trait Digimon card in the hand without paying the cost.",
                "【お互いのターン】相手のセキュリティが減ったとき、≪ディレイ≫。・特徴に「爬虫類型」/「竜人型」を持つ自分のデジモン1体を手札の特徴に「爬虫類型」/「竜人型」を持つデジモンカードにコストを支払わずに進化できる。",
                "【雙方回合】對方安全區卡片減少時，《延遲》。・我方1隻擁有「爬蟲類型」/「龍人型」特徵的數碼寶貝不需耗費消耗值即可進化成手牌中擁有「爬蟲類型」/「龍人型」特徵的數碼寶貝卡。",
                "【双方的回合】当对方的安防卡牌减少时，《延迟》。\n·可以不支付费用将我方1只拥有“爬虫类型”/“龙人型”特征的数码宝贝进化成手牌中拥有“爬虫类型”/“龙人型”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be used, if your opponent has 3 or fewer security cards, reduce the use cost by 4.",
                "このカードを使用するとき、相手のセキュリティが3枚以下なら、支払う使用コスト-4。",
                "使用此張卡片時，若對方安全區卡片在3張以下，耗費消耗值-4。",
                "当将要使用此卡牌时，若对方持有的安防卡牌不多于3张，则需支付的费用-4。",
            ),
        },
    ],
    effects: &[
        Effect::incoming_option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| would_be_used(ctx),
        }),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete_then_place(ctx),
        }),
        Effect::staged(
            When::WhenSecurityRemoved,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_FREE_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_highest_dp(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_BIG: CardDef = CardDef {
        number: "T-OPPB",
        name: "OppBigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OPPS",
        name: "OppSmallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Reptile] Lv.3 source + a [Dragonkin] Lv.4 hand target with a red Lv.3 line.
    static REPTILE3: CardDef = CardDef {
        number: "T-REP3",
        name: "Reptilemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::REPTILE],
        ..CardDef::EMPTY
    };
    static DRAGON4: CardDef = CardDef {
        number: "T-DRA4",
        name: "Dragonkinmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::DRAGONKIN],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: deletes the highest-DP opponent Digimon and places the Option in the battle area; the
    // −4 use reduction applies because the opponent has ≤3 security.
    #[test]
    fn main_deletes_highest_dp_and_places_with_reduced_cost() {
        let reg = Registry::new(vec![&CARD, &OPP_BIG, &OPP_SMALL, &REPTILE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT21-093".into()];
        g.players[0].battle.push(inst(5, &["T-REP3"])); // §4-22 red colour anchor to use the red Option
        g.players[1].battle.push(inst(1, &["T-OPPB"])); // 12000 (highest)
        g.players[1].battle.push(inst(2, &["T-OPPS"])); // 3000
        g.players[1].security = vec!["T-OPPS".into(); 3]; // ≤3 → −4 use cost (8 → 4)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the highest-DP Digimon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-093")),
            "the Option landed in the battle area"
        );
        assert_eq!(
            c.memory,
            5 - 4,
            "use cost 8 reduced by 4 (opponent ≤3 security)"
        );
    }

    // ＜Delay＞: when the opponent's security is removed from, trash the Option and free-digivolve a
    // [Reptile] source into a hand [Dragonkin].
    #[test]
    fn delay_free_digivolves_on_opponent_security_removed() {
        // A friendly attacker that removes the opponent's security when it hits the player.
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Attackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER, &REPTILE3, &DRAGON4, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-ATK"])); // the attacker (removes opp security)
        g.players[0].battle.push(inst(2, &["T-REP3"])); // the [Reptile] digivolve source
        g.players[0]
            .battle
            .push(inst(3, &["BT21-093"]).with_effect_placement()); // the placed Option (entered a prior turn)
        g.players[0].hand = vec!["T-DRA4".into()]; // the digivolve target
        g.players[0].deck = vec!["T-OPPS".into(); 3]; // §8-1-3 draw
        g.players[1].security = vec![SecCard::down("T-OPPS".into())]; // one security to remove
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "the ＜Delay＞ Option was trashed"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-DRA4"),
            "the [Reptile] source free-digivolved into the hand [Dragonkin]"
        );
    }

    // §15-7-5: with no hand [Reptile]/[Dragonkin] to digivolve into, the ＜Delay＞ gate is still
    // offered and saying yes really trashes the Option (the §16-17 cost).
    #[test]
    fn the_delay_gate_is_offered_with_no_hand_target() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Attackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER, &REPTILE3, &DRAGON4, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-ATK"]));
        g.players[0].battle.push(inst(2, &["T-REP3"]));
        g.players[0]
            .battle
            .push(inst(3, &["BT21-093"]).with_effect_placement());
        g.players[0].hand = vec![]; // no [Reptile]/[Dragonkin] Digimon to digivolve into
        g.players[0].deck = vec!["T-OPPS".into(); 3];
        g.players[1].security = vec![SecCard::down("T-OPPS".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&DELAY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the ＜Delay＞ gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "the ＜Delay＞ cost was really paid (the Option was trashed)"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-REP3"),
            "nothing digivolved"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [Security]: delete the opponent's (the attacker's controller's) highest-DP Digimon.
    #[test]
    fn security_deletes_highest_dp_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-OPPB"])); // the attacker — also the sole target
        g.players[0].security = vec!["BT21-093".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 1),
            "the highest-DP Digimon was deleted"
        );
    }
}
