//! EX7-011 Megadramon（メガドラモン） — digimon / red / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Cyborg].
//! Digivolve: colors red; cost 3; level 4.
//! Effect: [特殊進化] 〔進化〕「三銃士」の記述があるLv.4:コスト3
//! 【登場時】【進化時】自分の手札/トラッシュから、特徴に「三銃士」を持つオプションカード1枚をこのデジモンの進化元の下に置くことで、DP6000以下の相手のデジモン1体を消滅させる。
//! Inherited: ≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_011::DELETE_PICK;
use crate::decision::prompt::catalog::ex7_011::PLACE_GATE;
use crate::decision::prompt::catalog::ex7_011::PLACE_PICK;

/// A [Three Musketeers] trait Option card (the placement cost material).
fn musketeer_option(d: LiveCard<'_>) -> bool {
    d.is_option_card() && crate::card_query::catalog::ex7_011::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: by placing 1 [3M] Option from hand/trash as this Digimon's bottom
/// dv card, delete 1 opponent Digimon with ≤6000 DP. Mandatory cost + effect; skipped if unpayable.
static PLACE_THEN_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: musketeer_option,
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&PLACE_PICK),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        {
            // Then delete 1 opponent Digimon with ≤6000 DP (mandatory; effective-DP read).
            let Some(target) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon()
                    .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
                false,
                &DELETE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX7-011",
    name: "メガドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Three Musketeers] in text: Cost 3 (`in_text`).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            in_text: Some(TextToken::ThreeMusketeers),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] By placing 1 Option card with the [Three Musketeers] trait from your hand or trash as this Digimon's bottom digivolution card, delete 1 of your opponent's Digimon with 6000 DP or less.",
            "【登場時】【進化時】自分の手札/トラッシュから、特徴に「三銃士」を持つオプションカード1枚をこのデジモンの進化元の下に置くことで、DP6000以下の相手のデジモン1体を消滅させる。",
            "【登場時】【進化時】從我方手牌/廢卡區中，將1張擁有「三槍手」特徵的行動卡放置在此數碼寶貝的進化元最下面，並消滅對方1隻DP值6000以下的數碼寶貝。",
            "【登场时】【进化时】可从我方的手牌/废弃区中，将1张拥有“三枪手”特征的选项卡牌置于此数码宝贝的进化源最下方，并消灭对方1只DP不高于6000的数码宝贝。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_DELETE_STAGES,
            },
        ),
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
    ],
    // [Inherited] ＜Piercing＞ — role-scoped keyword grant (live only while buried under a host).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static M_OPT: CardDef = CardDef {
        number: "T-MOPT",
        name: "Musketeer Option",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // Inherited ＜Piercing＞: live only while Megadramon sits as a digivolution card under a host.
    #[test]
    fn inherited_piercing_when_buried() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-011", "T-HOST"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "the buried Megadramon grants ＜Piercing＞ to its host"
        );
    }

    // The board both play tests share: two opponent Digimon, one inside the ≤6000 DP band.
    fn play_board(hand: &[&str]) -> Game {
        let mut g = base_game();
        g.memory = 10; // above the play cost of 7
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g.players[1].battle.push(inst(20, &["T-SMALL"])); // 3000 DP → deletable
        g.players[1].battle.push(inst(21, &["T-BIG"])); // 12000 DP → NOT a candidate
        g
    }

    // [On Play]: places the [3M] Option from hand as the bottom dv card, then deletes a ≤6000 DP
    // opponent Digimon.
    #[test]
    fn places_option_then_deletes_small_opponent() {
        let reg = Registry::new(vec![&CARD, &M_OPT, &SMALL, &BIG]);
        let mut e = Engine::new(play_board(&["EX7-011", "T-MOPT"]), &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            // Gate, then place: the single hand candidate. Delete: the only ≤6000 DP target.
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
                Answer::Iids(vec![20]),
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX7-011"))
            .expect("Megadramon is on the field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-MOPT"),
            "the Option was placed as the BOTTOM digivolution card"
        );
        assert!(c.players[0].hand.is_empty());
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 20), "deleted");
        assert!(c.players[1].battle.iter().any(|i| i.iid == 21), "too big");
    }

    // [When Digivolving] (the second box, same body): the same cost + delete off a digivolve.
    #[test]
    fn when_digivolving_places_option_then_deletes() {
        static RED4: CardDef = CardDef {
            number: "T-RED4",
            name: "Red4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &M_OPT, &SMALL, &BIG, &RED4]);
        let mut g = play_board(&["EX7-011", "T-MOPT"]);
        g.players[0].battle.push(inst(1, &["T-RED4"]));
        g.players[0].deck = vec!["T-SMALL".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
                Answer::Iids(vec![20]),
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved instance");
        assert_eq!(me.stack_bottom().map(String::as_str), Some("T-MOPT"));
        assert_eq!(me.stack_top().map(String::as_str), Some("EX7-011"));
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 20));
    }

    // §15-7-4: paying the placement is the player's choice — declining the labeled gate keeps the
    // Option in hand and deletes nothing.
    #[test]
    fn declining_the_place_gate_keeps_the_option() {
        let reg = Registry::new(vec![&CARD, &M_OPT, &SMALL, &BIG]);
        let mut e = Engine::new(play_board(&["EX7-011", "T-MOPT"]), &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                if d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&PLACE_GATE)
                    && d.prompt.intent == PickIntent::MayActivate
                {
                    saw_gate = true;
                }
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&PLACE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(saw_gate, "the placement cost was offered as a gate");
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MOPT"),
            "declined → the Option stays in hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "declined → nothing was deleted"
        );
    }

    // No [3M] Option in hand or trash → the whole clause is skipped (unpayable §15-7-2 cost).
    #[test]
    fn skips_when_no_option_to_place() {
        let reg = Registry::new(vec![&CARD, &M_OPT, &SMALL, &BIG]);
        let mut e = Engine::new(play_board(&["EX7-011"]), &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "no placeable Option ⇒ no placement and no delete"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
