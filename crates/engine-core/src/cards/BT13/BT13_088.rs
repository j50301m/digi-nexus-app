//! BT13-088 Belphemon: Sleep Mode（ベルフェモン：スリープモード） — Digimon / Purple / Lv.6 / DP 11000 / play 11 / Mega / Virus
//! Traits: Demon Lord · Seven Great Demon Lords
//! Digivolve: [Special Digivolution Condition] [Digivolve] 1 from [Belphemon: Rage Mode]
//! [Effect]
//!   [On Play][When Digivolving] By placing 1 [Belphemon: Rage Mode] from your trash as this Digimon's
//!     top digivolution card, until the end of your opponent's turn, this Digimon can't attack and
//!     isn't affected by your opponent's effects.
//!   [Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, by trashing 2 cards in your
//!     hand, end the attack.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: §15-7.

use crate::card_query::catalog::bt13_088 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_088::END_ATTACK_GATE;
use crate::decision::prompt::catalog::bt13_088::END_ATTACK_PICK;
use crate::decision::prompt::catalog::bt13_088::PLACE_GATE;

// [On Play][When Digivolving]: place a [Belphemon: Rage Mode] from trash as the TOP digivolution
// card → self can't attack + opponent-effect immune until end of opp turn.
use crate::decision::prompt::catalog::bt13_088::PLACE_PICK;

static PLACE_RAGE_THEN_LOCK_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
        host: CostPlacementHost::This,
        accept: |d| query::PRINTED_1.matches(&d),
        count: CostCardCount::Exact(1),
        auto_all: true,
        prompt: &PLACE_PICK,
        below_top: true,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        let dur = until_their_turn_end(ctx);
        {
            Ok(Outcome::Sequence(vec![
                // "this Digimon can't attack" until opp turn-end.
                Op::Restrict {
                    iid: me.clone(),
                    restriction: Restriction::Attack,
                    duration: dur.clone(),
                },
                // "isn't affected by your opponent's effects" until opp turn-end.
                Op::GrantImmunity {
                    targets: vec![me],
                    immunity: Immunity::OpponentAllEffects,
                    duration: dur,
                },
            ]))
        }
    }),
});

// [Opponent's Turn][OPT] when an opponent's Digimon attacks, by trashing 2 cards in hand, end the attack.
static OPP_ATTACK_END_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let hand_len = ctx.game.own_hand().len();
        if hand_len < 2 {
            return false; // §15-7-3: can't pay "trash 2" in full
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&END_ATTACK_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(2),
            auto_single: false,
            prompt: &END_ATTACK_PICK,
        }),
        benefit: &EffectStage::Process(|_ctx, _| Ok(Outcome::Sequence(vec![Op::EndTheAttack]))),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT13-088",
    name: "ベルフェモン：スリープモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    // [Special Digivolution Condition] [Digivolve] 1 from [Belphemon: Rage Mode].
    digivolve: &[
        // The printed cost-area line, official card list: "Digivolve Cost 1: Purple 3 from Lv.5".
        // It was missing entirely — the card carried only its special condition, so a
        // plain purple Lv.5 could not digivolve into this at all. Authored from the official face,
        // NOT from `storage/cards.jsonl`, whose entry for this card ({purple, cost 0, level 2}) is
        // crawler noise: a Lv.6 Mega has no level-2 line and the printed cost is 3.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 1 from [Belphemon: Rage Mode] — the
        // pre-BT14 printing, where the price LEADS and no "Cost" is written.
        DigivolveReq {
            name_exact: Some("ベルフェモン：レイジモード"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] By placing 1 [Belphemon: Rage Mode] from your trash as this Digimon's top digivolution card, until the end of your opponent's turn, this Digimon can't attack and isn't affected by your opponent's effects.",
                "【登場時】【進化時】自分のトラッシュから、「ベルフェモン:レイジモード」1枚をこのデジモンの進化元の上に置くことで、次の相手のターン終了まで、このデジモンはアタックできず、相手の効果を受けない。",
                "【登場時】【進化時】從我方廢卡區中，將1張「貝爾菲獸：憤怒型態」放置在此數碼寶貝的進化元上，在下一個對方回合結束前，此數碼寶貝無法攻擊，也不受對方的效果影響。",
                "【登场时】【进化时】可从我方的废弃区中，将1张“贝尔菲兽：愤怒形态”置于此数码宝贝的进化源最上方，直到下个对方的回合结束为止，此数码宝贝无法攻击，不受到对方效果的影响。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When an opponent's Digimon attacks, by trashing 2 cards in your hand, end the attack.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、自分の手札を2枚破棄することで、そのアタックを終了する。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，廢除我方手牌2張，使該攻擊結束。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可丢弃我方的2张手牌，并结束该次攻击。",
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
                stages: &PLACE_RAGE_THEN_LOCK_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_RAGE_THEN_LOCK_STAGES,
            },
        ),
        Effect::staged(
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &OPP_ATTACK_END_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RAGE: CardDef = CardDef {
        number: "T-RAGE",
        name: "ベルフェモン：レイジモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // [When Digivolving]: digivolve from Rage Mode (cost 1), place a trash Rage Mode as TOP under-card
    // → self can't attack + opponent-effect immune.
    #[test]
    fn places_rage_as_top_digivolution_and_locks() {
        let reg = Registry::new(vec![&CARD, &RAGE, &FILLER]);
        let mut g = base();
        // a Rage Mode on field (the digivolve source).
        g.players[0].battle.push(inst(1, &["T-RAGE"]));
        g.players[0].hand = vec!["BT13-088".into()];
        g.players[0].trash = vec!["T-RAGE".into()]; // the placement cost card
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            )); // pay the placement
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let inst1 = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("alive");
        // stack: [..base.., T-RAGE (placed top digivolution), BT13-088 (active top)].
        let n = inst1.stack().len();
        assert_eq!(inst1.stack_top().map(String::as_str), Some("BT13-088"));
        assert_eq!(
            inst1.stack().get(n - 2).map(String::as_str),
            Some("T-RAGE"),
            "Rage Mode placed directly below the active top"
        );
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "can't attack"
        );
        assert!(
            mods.contains(&Modifier::Immune(Immunity::OpponentAllEffects)),
            "opponent-effect immune"
        );
    }

    // [Opponent's Turn] when an opp Digimon attacks: trash 2 → end the attack.
    #[test]
    fn opp_attack_ended_by_trashing_two() {
        let reg = Registry::new(vec![&CARD, &RAGE, &FILLER, &OPP]);
        let mut g = base();
        g.turn = 1; // opponent's turn
        // Memory on p1's (the attacker's) side so the turn isn't already over — else the §16-16
        // turn-end gate would make iid 20's attack illegal (`base()` leaves memory on p0's side).
        g.memory = 0;
        // p0's Belphemon: Sleep Mode (the defender carrying the box).
        g.players[0].battle.push(inst(1, &["T-RAGE", "BT13-088"]));
        g.players[0].hand = vec!["T-FILL".into(), "T-FILL".into()];
        // p1 attacks the player.
        let mut opp = inst(20, &["T-OPP"]);
        opp.suspended = false;
        g.players[1].battle.push(opp);
        g.players[0].security = vec!["T-FILL".into()]; // a security card the attack would hit
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut ended = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                ended = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    ended = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(ended, "the end-the-attack gate was offered");
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 0, "2 cards trashed from hand");
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the attack ended — security untouched"
        );
    }

    // box0 [On Play]: playing Belphemon: Sleep Mode from hand also places a trash Rage Mode as the
    // TOP digivolution card and locks it.
    #[test]
    fn on_play_places_rage_and_locks() {
        let reg = Registry::new(vec![&CARD, &RAGE]);
        let mut g = base();
        g.memory = 11;
        g.players[0].hand = vec!["BT13-088".into()];
        g.players[0].trash = vec!["T-RAGE".into()]; // the placement cost card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind,
            )); // pay the placement
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let inst1 = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT13-088"))
            .expect("on field");
        let n = inst1.stack().len();
        assert_eq!(
            inst1.stack().get(n - 2).map(String::as_str),
            Some("T-RAGE"),
            "Rage Mode placed directly below the active top"
        );
        let mods = crate::collect_modifiers(c, &reg, inst1.iid);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "can't attack"
        );
        assert!(
            mods.contains(&Modifier::Immune(Immunity::OpponentAllEffects)),
            "opponent-effect immune"
        );
    }
}
