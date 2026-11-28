//! BT21-077 Regulusmon（レグルスモン） — Digimon / Purple·Red / Lv.5 / DP 7000 / play 7 / Ultimate / Virus /
//!   [Evil Dragon].
//! Digivolve: Purple·Red Lv.4: Cost 4. [Special Digivolution Condition] [Digivolve] Lv.4 w/[Gammamon]
//!   in text: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] By trashing 1 card with [Gammamon] in its text from your hand, give 1
//!     of your opponent's Digimon ＜Collision＞ and "[Start of Your Main Phase] This Digimon attacks."
//!     until their turn ends.
//!   [On Deletion] You may play 1 [Canoweissmon] or 1 level 4 or lower Digimon card with [Gammamon] in
//!     its text from your trash without paying the cost.
//! [Inherited]
//!   [On Deletion] You may play 1 level 4 or lower Digimon card with [Gammamon] in its text from your
//!     trash without paying the cost.
//! [Security] (none)
//!
//! References: Q4586, Q4587, §15-15-5, §15-7, §15-7-5, §4-24.

use crate::card_query::catalog::bt21_077 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_077::PLAY_INH_GATE;
use crate::decision::prompt::catalog::bt21_077::PLAY_TOP_GATE;
use crate::decision::prompt::catalog::bt21_077::TARGET_PICK;
use crate::decision::prompt::catalog::bt21_077::TRASH_GATE;
use crate::decision::prompt::catalog::bt21_077::TRASH_PICK;

/// "1 [Canoweissmon] OR 1 ≤Lv4 [Gammamon]-text Digimon" — the printed [On Deletion] play predicate.
fn canoweiss_or_gammamon_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::NAME_EXACT_1.matches(&d)
            || (d.printed_level().matches(|l| l <= 4)
                && crate::card_query::catalog::bt21_077::TEXT_GAMMAMON.matches(&d)))
}

/// "1 ≤Lv4 [Gammamon]-text Digimon" — the inherited [On Deletion] play predicate.
fn gammamon_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::bt21_077::TEXT_GAMMAMON.matches(&d)
}

static ON_PLAY_GRANT_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| crate::card_query::catalog::bt21_077::TEXT_GAMMAMON.matches(&d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let dur = until_their_turn_end(ctx);
        {
            // Which opponent Digimon receives ＜Collision＞ + the force-attack (mandatory; forced
            // when one). §15-7-2: chosen only once the cost was actually paid.
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PICK)?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![target.clone()],
                    keyword: Kw::Collision,
                    duration: dur.clone(),
                },
                Op::GrantEffect {
                    targets: vec![target],
                    source: "BT21-077".to_string(),
                    effect_idx: 3, // the granted force-attack body below
                    expires: dur,
                },
            ]))
        }
    }),
});

/// The GRANTED "[Start of Your Main Phase] This Digimon attacks" body (`ActiveAt::Granted`). Fires on
/// the grantee-OWNER's Main-phase start (§ turn-player gate); forces the grantee to attack.
fn granted_force_attack(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR (the grantee owner's) Main Phase]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ForceAttack {
        attacker: me,
        end_of_turn: false,
        suspend: true,
        digimon_only: false,
    }]))
}

fn on_deletion_top(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Trash],
        canoweiss_or_gammamon_le4,
        &PLAY_TOP_GATE,
    )
}

fn on_deletion_inherited(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], gammamon_le4, &PLAY_INH_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT21-077",
    name: "レグルスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Gammamon] in text: Cost 3.
        DigivolveReq {
            level: Some(4),
            in_text: Some(TextToken::Gammamon),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::EVIL_DRAGON],
    effect_texts: &[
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
                "[On Play] [When Digivolving] By trashing 1 card with [Gammamon] in its text from your hand, give 1 of your opponent's Digimon ＜Collision＞ and \"[Start of Your Main Phase] This Digimon attacks.\" until their turn ends.",
                "【登場時】【進化時】自分の手札から、「ガンマモン」の記述があるカード1枚を破棄することで、相手のターン終了まで、相手のデジモン1体に≪衝突≫と「【自分のメインフェイズ開始時】このデジモンでアタックする。」の効果を与える。",
                "【登場時】【進化時】從我方手牌中，廢除1張有記載「伽馬獸」的卡片，在對方回合結束前，造成對方1隻數碼寶貝《衝突》和「【我方主要階段開始時】使用此數碼寶貝進行攻擊。」的效果。",
                "【登场时】【进化时】可从我方的手牌中，丢弃1张记述有“伽马兽”的卡牌，直到对方的回合结束为止，给与对方的1只数码宝贝《冲突》和“【我方的主要阶段开始时】用此数码宝贝进行攻击。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 [Canoweissmon] or 1 level 4 or lower Digimon card with [Gammamon] in its text from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、「カノーヴァイスモン」1枚か「ガンマモン」の記述があるLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張「卡諾維斯獸」或有記載「伽馬獸」Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张“卡诺维斯兽”或1张记述有“伽马兽”且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 4 or lower Digimon card with [Gammamon] in its text from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、「ガンマモン」の記述があるLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張有記載「伽馬獸」Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张记述有“伽马兽”且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[3],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] This Digimon attacks.",
                "【自分のメインフェイズ開始時】このデジモンでアタックする。",
                "【我方主要階段開始時】使用此數碼寶貝進行攻擊。",
                "【我方的主要阶段开始时】用此数码宝贝进行攻击。",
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
                stages: &ON_PLAY_GRANT_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_GRANT_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_top(ctx),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_force_attack(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_inherited(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Gammamon]-name card (has [Gammamon] in its text via name-contains) — the trash cost fodder
    // AND a ≤Lv4 replay candidate.
    static GAMMA: CardDef = CardDef {
        number: "T-GAMMA",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // [On Play]: trash a [Gammamon] card, grant an opponent Digimon ＜Collision＞ + the force-attack effect.
    #[test]
    fn on_play_grants_collision_and_force_attack() {
        let reg = Registry::new(vec![&CARD, &GAMMA, &OPP]);
        let mut g = game();
        g.memory = 8;
        g.players[0].hand = vec!["BT21-077".into(), "T-GAMMA".into()];
        g.players[1].battle.push(inst(2, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Collision),
            "opponent Digimon gained ＜Collision＞"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i
                    .installed()
                    .iter()
                    .any(|x| x.source == "BT21-077" && x.effect_idx == 3)),
            "the granted force-attack body was installed"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-GAMMA"),
            "the [Gammamon] card was trashed"
        );
    }

    // [When Digivolving]: trash a [Gammamon] card, grant an opponent Digimon ＜Collision＞ + the
    // force-attack effect (separate effect slot from [On Play]'s identical body).
    #[test]
    fn when_digivolving_grants_collision_and_force_attack() {
        static SRC4: CardDef = CardDef {
            number: "T-S4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &GAMMA, &OPP]);
        let mut g = game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-S4"], false));
        g.players[0].hand = vec!["BT21-077".into(), "T-GAMMA".into()];
        g.players[0].deck = vec!["T-S4".into()]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(2, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Collision),
            "opponent Digimon gained ＜Collision＞ on digivolve"
        );
    }

    // §15-7-5: with no opponent Digimon to receive the grant, the trash gate is still offered and
    // saying yes really trashes the [Gammamon]-text hand card.
    #[test]
    fn the_trash_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &GAMMA, &OPP]);
        let mut g = game();
        g.memory = 8;
        g.players[0].hand = vec!["BT21-077".into(), "T-GAMMA".into()];
        // p1 has no Digimon at all — the grant has no recipient.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&TRASH_GATE)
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
                        == Some(&TRASH_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        assert!(saw_gate, "the trash gate was offered with an empty benefit");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-GAMMA"),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // effect[3] the GRANTED "[Start of Your Main Phase] This Digimon attacks" body, driven directly
    // via `Instance::installed` (BT12-107 idiom).
    #[test]
    fn granted_force_attack_fires_on_recipients_main() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Breeding; // advance lands on Main → fires StartOf(Main)
        g.turn_count = 3;
        let mut atk = inst(1, &["T-OPP"], false);
        atk.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT21-077".to_string(),
            effect_idx: 3,
            expires: crate::DurationData::UntilNextTurn,
        });
        g.players[1].battle.push(atk);
        // p0 (the user) has no security → the forced player-attack wins for p1.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.winner(),
            Some(1),
            "forced attack on a 0-security player wins for p1"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "attacker suspended"
        );
    }

    // inherited [On Deletion]: a buried Regulusmon plays a ≤Lv4 [Gammamon]-text Digimon from the trash
    // free (the narrower box, no [Canoweissmon] exception).
    #[test]
    fn inherited_on_deletion_plays_gammamon_from_trash() {
        static DEL2: CardDef = CardDef {
            number: "T-DEL2",
            name: "Delmon2",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static CARRIER77: CardDef = CardDef {
            number: "T-CAR77",
            name: "Carrier77mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GAMMA, &DEL2, &CARRIER77]);
        let mut g = game();
        g.players[0]
            .battle
            .push(inst(1, &["BT21-077", "T-CAR77"], false)); // Regulusmon buried under a carrier
        g.players[0].battle.push(inst(2, &["T-DEL2"], false));
        g.players[0].trash = vec!["T-GAMMA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GAMMA")),
            "the [Gammamon] Digimon was played from the trash (inherited box)"
        );
    }

    // [On Deletion] (top): play a ≤Lv4 [Gammamon]-text Digimon from the trash free.
    #[test]
    fn on_deletion_plays_gammamon_from_trash() {
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GAMMA, &DEL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT21-077"], false)); // will be deleted
        g.players[0].battle.push(inst(2, &["T-DEL"], false));
        g.players[0].trash = vec!["T-GAMMA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-GAMMA")),
            "the [Gammamon] Digimon was played from the trash"
        );
    }
}
