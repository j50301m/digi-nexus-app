//! BT19-021 Xiquemon（シーチューモン） — Digimon / Blue / Lv.4 / DP 5000 / play cost 5 / Champion / Vaccine /
//!   [Avian].
//! Digivolve: Blue Lv.3: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] Return 1 of your opponent's level 3 Digimon to the hand.
//!   (Rule) Trait: Has [Aquatic] Type.
//! [Inherited]
//!   ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)
//! Q&A: Q3077 — the (Rule) always treats this card as if it also has the [Aquatic] type trait.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_021::BOUNCE_PICK;

fn bounce_opp_lv3(ctx: &Ctx) -> RunResult {
    let filter = Filter::opponent_digimon().min_level(3).max_level(3);
    if ctx.all_digimons(filter.clone()).is_empty() {
        return Ok(Outcome::Nothing); // nothing to return
    }
    match ctx.pick_digimon_prompt(filter, false, &BOUNCE_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT19-021",
    name: "シーチューモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AVIAN],
    rule_traits: &["水棲型"],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] Return 1 of your opponent's level 3 Digimon to the hand.",
            "【登場時】【進化時】Lv.3の相手のデジモン1体を手札に戻す。",
            "【登場時】【進化時】將對方1隻Lv.3的數碼寶貝放回手牌。",
            "【登场时】【进化时】将对方1只Lv.3的数码宝贝放回到其手牌中。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| bounce_opp_lv3(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| bounce_opp_lv3(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Oppthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Oppfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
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

    #[test]
    fn has_aquatic_rule_trait() {
        let traits: Vec<&str> = test_base_traits(&CARD).collect();
        assert!(traits.contains(&"鳥型"), "keeps printed [Avian]");
        assert!(traits.contains(&"水棲型"), "(Rule) [Aquatic]");
    }

    // [On Play]: bounce the opponent's level-3 Digimon (and trash its digivolution cards, §4-7-8).
    #[test]
    fn on_play_bounces_opponent_level_three() {
        let reg = Registry::new(vec![&CARD, &OPP3, &OPP4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-021".into()];
        g.players[1].battle.push(inst(8, &["T-FILL", "T-OPP3"])); // Lv.3 with a digivolution card
        g.players[1].battle.push(inst(9, &["T-OPP4"])); // Lv.4 — never a candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![8])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 8),
            "the Lv.3 left the field"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-OPP3"),
            "top card returned to hand"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-FILL"),
            "§4-7-8 under-card trashed"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 9),
            "the Lv.4 untouched"
        );
    }

    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Source3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // effect[1] [When Digivolving]: same bounce body, driven by a real digivolve action.
    #[test]
    fn when_digivolving_bounces_opponent_level_three() {
        let reg = Registry::new(vec![&CARD, &SRC3, &OPP3, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-S3"])); // Lv.3 blue digivolve source
        g.players[0].hand = vec!["BT19-021".into()];
        g.players[0].deck = vec!["T-S3".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(8, &["T-OPP3"]));
        g.players[1].battle.push(inst(9, &["T-OPP4"]));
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&8) => {
                    e.answer_choice(Answer::Iids(vec![8]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 8),
            "the Lv.3 left the field via [When Digivolving]"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-OPP3"),
            "returned to hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 9),
            "the Lv.4 untouched"
        );
    }

    // Inherited ＜Jamming＞ granted only as a digivolution card under a top.
    #[test]
    fn inherited_jamming() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT19-021", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["BT19-021"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "inherited ＜Jamming＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Jamming),
            "not printed on top"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Jamming);
    }
}
