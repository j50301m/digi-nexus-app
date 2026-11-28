//! BT17-085 Rika Nonaka.
//! tamer; yellow; play cost 3; level none; DP none.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.[Main] By placing this Tamer and 1 [Kyubimon] and 1 [Taomon] from your trash as 1 of your [Renamon]'s bottom digivolution cards, that Digimon may digivolve into [Sakuyamon] in the hand for a digivolution cost of 4, ignoring its digivolution requirements. If this effect digivolved, you may return 1 Option card from your trash to the hand.
//! Inherited:
//! None.
//! Security:
//! [Security] Play this card without paying the cost.

use crate::card_query::catalog::bt17_085 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_085::MAIN_GATE;
use crate::decision::prompt::catalog::bt17_085::RENAMON_PICK;
use crate::decision::prompt::catalog::bt17_085::RETURN_PICK;
use crate::decision::prompt::catalog::bt17_085::SAKUYAMON_PICK;

/// Your battle [Renamon] (exact-name bracket — the placement host).
fn your_renamon(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.matches_name(iid, &query::NAME_EXACT_RENAMON))
        .collect()
}

fn start_of_main(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller || ctx.all_digimons(Filter::opponent_digimon()).is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[Main]` legality: a [Renamon] in play AND 1 [Kyubimon] + 1 [Taomon] in trash.
fn can_combo(ctx: &Ctx) -> bool {
    if ctx.self_iid.clone().is_none() || your_renamon(ctx).is_empty() {
        return false;
    }
    let kyubi = ctx.game.trash(ctx.controller).iter().position(|c| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_KYUBIMON.matches(&d)
        })
    });
    let Some(kyubi) = kyubi else { return false };
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .any(|(i, c)| {
            i != kyubi
                && ctx.registry.get(c).is_some_and(|d| {
                    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_3.matches(&d)
                })
        })
}

static MAIN_COMBO_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashPairUnder {
        first: CostTrashCard {
            accept: |d| {
                d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_KYUBIMON.matches(&d)
            },
            prompt: &CARD_PLACEMENT_PICK,
            auto_single: false,
        },
        second: CostTrashCard {
            accept: |d| {
                d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_3.matches(&d)
            },
            prompt: &CARD_PLACEMENT_PICK,
            auto_single: false,
        },
        host: CostPlacementHost::Field {
            candidates: your_renamon,
            prompt: &RENAMON_PICK,
            auto_single: true,
        },
        host_first: false,
        include_self: true,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        let Some(host) = input.paid().and_then(|paid| paid.placement_host(0)) else {
            return Ok(Outcome::Nothing);
        };
        then_digivolve_into_sakuyamon(ctx, host)
    }),
});

/// "…that Digimon may digivolve into [Sakuyamon] in your hand for cost 4, ignoring its digivolution
/// requirements. If this effect digivolved, you may return 1 Option card from your trash to the
/// hand." Q2867: the digivolve is "may". Both halves read the zones the cost left, so the trash
/// index is the live one and the just-placed cards are simply gone from it.
fn then_digivolve_into_sakuyamon(ctx: &Ctx, host: Iid) -> RunResult {
    let p = ctx.controller;
    let sakuyamon = ctx.effect_digivolve_candidates(
        &host,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt17_085::IGNORE_ALL.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| query::NAME_EXACT_SAKUYAMON.matches(&d),
    );
    if sakuyamon.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = sakuyamon
        .iter()
        .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
        .collect();
    let Some(hand_index) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &SAKUYAMON_PICK)?
        .first()
        .and_then(|&pos| sakuyamon.get(pos))
        .copied()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: host,
            hand_index,
            payment: Payment::Specified(4),
            requirements: crate::effect_evolution::catalog::bt17_085::IGNORE_ALL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }],
        move |ctx, applied| {
            // "If this effect digivolved" — read from the op's own report, not from having chosen.
            if !applied.took_effect(0) {
                return Ok(Outcome::Nothing);
            }
            let opt_indices: Vec<usize> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| d.is_option_card()))
                .map(|(i, _)| i)
                .collect();
            if opt_indices.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = opt_indices
                .iter()
                .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
                .collect();
            let Some(index) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
                .first()
                .and_then(|&pos| opt_indices.get(pos))
                .copied()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![index],
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-085",
    name: "牧野留姫",
    card_type: CardType::Tamer,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方的數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By placing this Tamer and 1 [Kyubimon] and 1 [Taomon] from your trash as 1 of your [Renamon]'s bottom digivolution cards, that Digimon may digivolve into [Sakuyamon] in the hand for a digivolution cost of 4, ignoring its digivolution requirements. If this effect digivolved, you may return 1 Option card from your trash to the hand.",
                "【メイン】このテイマーと自分のトラッシュの「キュウビモン」と「タオモン」1枚ずつを自分の「レナモン」1体の進化元の下に置くことで、そのデジモンを手札の「サクヤモン」に進化条件を無視して進化コスト4で進化できる。この効果で進化したなら、自分のトラッシュから、オプションカード1枚を手札に戻せる。",
                "【主要】將此馴獸師和我方廢卡區的「九尾狐獸」和「祭師獸」各1張放置在我方1隻「妖狐獸」的進化元下面，該數碼寶貝可無視進化條件耗費進化消耗值4進化成手牌中的「沙古牙獸」。若以此效果進化，從我方廢卡區中，將1張行動卡放回手牌。",
                "【主要】可将此驯兽师，和我方废弃区中的1张“九尾兽”和1张“道士兽”置于我方1只“狐狸兽”的进化源最下方，并可以无视进化条件支付4费用将该数码宝贝进化成手牌中的“咲耶兽”。若通过此效果进化，则可以从我方的废弃区中，将1张选项卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(can_combo)),
                stages: &MAIN_COMBO_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RENAMON: CardDef = CardDef {
        number: "T-REN",
        name: "レナモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static KYUBIMON: CardDef = CardDef {
        number: "T-KYU",
        name: "キュウビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static TAOMON: CardDef = CardDef {
        number: "T-TAO",
        name: "タオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static SAKUYAMON: CardDef = CardDef {
        number: "T-SAK",
        name: "サクヤモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(13),
        // a printed line that does NOT accept Renamon (Lv.3) — proves "ignoring reqs".
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPTION: CardDef = CardDef {
        number: "T-OPT",
        name: "Yellow プラグイン",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: opponent has a Digimon → +1 memory.
    #[test]
    fn start_of_main_gains_memory() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-085"]));
        g.players[1].battle.push(inst(2, &["T-FOE"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().memory - before,
            1,
            "+1 memory (opponent has a Digimon)"
        );
    }

    // [Main]: place this Tamer + Kyubimon + Taomon under Renamon, digivolve into Sakuyamon (cost 4),
    // then return an Option from trash.
    #[test]
    fn main_places_digivolves_and_returns_option() {
        let reg = Registry::new(vec![
            &CARD, &RENAMON, &KYUBIMON, &TAOMON, &SAKUYAMON, &OPTION, &FILL,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6; // pays the cost-4 digivolve
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-085"])); // Rika (self)
        g.players[0].battle.push(inst(2, &["T-REN"])); // the host [Renamon]
        g.players[0].hand = vec!["T-SAK".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
        g.players[0].trash = vec!["T-KYU".into(), "T-TAO".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                DecisionKind::ChooseMaterials {
                    constraints,
                    locations,
                    min,
                    ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("selected Tamer or Digimon host");
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[host], min)
                            .expect("named pair and selected host"),
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the [Renamon] stack");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-SAK"),
            "digivolved into Sakuyamon"
        );
        assert!(
            host.stack().contains(&"BT17-085".to_string()),
            "Rika placed under as a digivolution card"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OPT".to_string()),
            "the Option was returned from trash"
        );
        assert_eq!(c.memory, 2, "paid the cost-4 digivolve (6 → 2)");
    }

    // Q2867: place but DECLINE the digivolve — the Option return does NOT happen (no digivolve).
    #[test]
    fn main_places_but_declines_digivolve_no_option_return() {
        let reg = Registry::new(vec![
            &CARD, &RENAMON, &KYUBIMON, &TAOMON, &SAKUYAMON, &OPTION, &FILL,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-085"]));
        g.players[0].battle.push(inst(2, &["T-REN"]));
        g.players[0].hand = vec!["T-SAK".into()];
        g.players[0].trash = vec!["T-KYU".into(), "T-TAO".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        let mut gate = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gate += 1;
                    e.answer_choice(Answer::Bool(gate == 1)) // place yes, digivolve no
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the [Renamon] stack");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("T-REN"),
            "stayed Renamon (declined)"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-OPT".to_string()),
            "the Option was NOT returned (no digivolve)"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT17-085".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT17-085")),
            "Rika was played from security for free"
        );
    }
}
