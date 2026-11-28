//! ST13-13 RaijiLudomon（ライジルドモン） — Black Digimon, Lv.5, DP 7000, play cost 7, Ultimate,
//! [Armor]/[Legend-Arms], Data.
//! Digivolve: cost 3 from a Lv.4 Black OR Red.
//! Effect: [Opponent's Turn] This Digimon can't be deleted by your opponent's effects.
//! Inherited: [End of Your Turn] You may DNA digivolve this Digimon and one of your other Digimon
//!            in play into a Digimon card in your hand for its DNA digivolve cost.
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST13-13",
    name: "ライジルドモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::ARMOR, crate::TypeTrait::LEGEND_ARMS],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[End of Your Turn]",
            "【自分のターン終了時】",
            "【我方回合結束時】",
            "【我方的回合结束时】",
        )),
        text: PromptText::new(
            "[End of Your Turn] You may DNA digivolve this Digimon and one of your other Digimon in play into a Digimon card in your hand for its DNA digivolve cost.",
            "【自分のターン終了時】このデジモンと他の自分のデジモンで、手札のデジモンカードにコストを支払ってジョグレス進化できる。",
            "【我方回合結束時】使用此數碼寶貝和我方其他數碼寶貝，耗費消耗值即可合體進化成手牌中的數碼寶貝卡。",
            "【我方的回合结束时】可以支付费用，将此数码宝贝和我方的其它数码宝贝合步进化成手牌中的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::EndOfTurn,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| end_of_turn_granted_dna(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Immune(Immunity::DeletionByOpponentEffects)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An opponent card whose [Main] deletes iid 10.
    static OPP_DELETER: CardDef = CardDef {
        number: "T-OPPDEL",
        name: "OppDeleter",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: _ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The Black Lv.4 RaijiLudomon sits under — one DNA source (its top card).
    static BLACK4: CardDef = CardDef {
        number: "T-BK4",
        name: "Black4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static RED4: CardDef = CardDef {
        number: "T-RD4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The DNA-capable hand card the granted digivolution merges the pair into.
    static DNAMON: CardDef = CardDef {
        number: "T-DNA",
        name: "Dnamon",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    #[test]
    fn cannot_be_deleted_by_effect_on_opponents_turn() {
        let reg = Registry::new(vec![&CARD, &OPP_DELETER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5;
        g.players[0].battle.push(stack_of(10, &["ST13-13"])); // p0's protected Digimon
        g.players[1].battle.push(stack_of(20, &["T-OPPDEL"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 20 }, &[]);
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 10),
            "the [Opponent's Turn] immunity blocked the effect deletion"
        );
    }

    #[test]
    fn deletable_by_effect_on_your_own_turn() {
        // The protection window is [Opponent's Turn] only — on p0's own turn it is gone.
        let reg = Registry::new(vec![&CARD, &OPP_DELETER]);
        let mut g = Game::new();
        g.turn = 0; // p0's own turn → window closed
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(10, &["ST13-13"]));
        g.players[0].battle.push(stack_of(20, &["T-OPPDEL"])); // p0's own deleter
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 20 }, &[]);
        assert!(
            e.committed().players[0].battle.iter().all(|i| i.iid != 10),
            "no protection on the controller's own turn"
        );
    }

    // Scope: DURING the opponent's turn (window live), YOUR OWN effect still deletes
    // RaijiLudomon — the printed text bars only the OPPONENT's effects. Driven cross-turn via an
    // own-side `OnAnyDeletion` observer. Revert the persistent to the unscoped
    // `DeletionByEffects` → the own-side deletion is wrongly blocked → this fails.
    #[test]
    fn own_effect_still_deletes_on_opponents_turn() {
        // p1 [Main]: delete p0's iid 9 (the trigger fodder).
        static FODDER_KILLER: CardDef = CardDef {
            number: "T-FKILL",
            name: "Fodderkillmon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(9),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        // p0 observer: when any Digimon is deleted, p0's OWN effect deletes iid 10.
        static OWN_OBSERVER: CardDef = CardDef {
            number: "T-OOBS",
            name: "OwnObservermon",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::OnAnyDeletion,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(10),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static FODDER: CardDef = CardDef {
            number: "T-FOD",
            name: "Foddermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(1),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FODDER_KILLER, &OWN_OBSERVER, &FODDER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — the window is LIVE
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(10, &["ST13-13"]));
        g.players[0].battle.push(stack_of(9, &["T-FOD"]));
        g.players[0].battle.push(stack_of(5, &["T-OOBS"]));
        g.players[1].battle.push(stack_of(20, &["T-FKILL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 9),
            "the fodder really died (the observer had its trigger)"
        );
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 10),
            "YOUR OWN effect deletes RaijiLudomon inside the [Opponent's Turn] window"
        );
    }

    // Inherited [End of Your Turn]: DNA digivolve the carrier + one other Digimon into a
    // DNA-capable hand card.
    #[test]
    fn inherited_end_of_turn_dna_digivolves_the_pair() {
        let reg = Registry::new(vec![&CARD, &OPP_DELETER, &BLACK4, &RED4, &DNAMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0; // §6-6-4 postpones the handover, so the result stays observable
        g.next_iid = 100;
        // RaijiLudomon is a digivolution card of iid 1 — that is where the inherited box lives.
        g.players[0].battle.push(stack_of(1, &["ST13-13", "T-BK4"]));
        g.players[0].battle.push(stack_of(2, &["T-RD4"]));
        g.players[0].hand = vec!["T-DNA".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-2-3 draw
        g.players[1].deck = vec!["T-FILL".into(); 4]; // the opponent's opening draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            // The activation gate, then the one DNA window: [target, host slot, partner].
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1, 2,
            ]))))],
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DNA"))
            .expect("the DNA-digivolved Digimon is on the field");
        assert!(dna.stack().iter().any(|x| x == "ST13-13"));
        assert!(dna.stack().iter().any(|x| x == "T-RD4"));
        assert!(!c.players[0].hand.iter().any(|x| x == "T-DNA"));
    }
}
