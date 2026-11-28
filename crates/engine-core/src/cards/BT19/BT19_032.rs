//! BT19-032 Airdramon（エアドラモン） — Digimon / Yellow / Lv.4 / DP 4000 / play 4 / Champion / Vaccine /
//!   [Mythical Beast].
//! Digivolve: Yellow Lv.3: Cost 2.
//! [Effect] [On Deletion] Give 1 of your opponent's Digimon ＜Security A. -1＞ until the end of their
//!   turn. Then, if you have 2 or fewer security cards, ＜Recovery +1 ≪Deck≫＞.
//! [Inherited] ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!   card, it isn't deleted.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_032::SECA_MINUS;

// [On Deletion]: give 1 opp Digimon ＜Security A. -1＞ until their turn ends; then, if ≤2 security,
// ＜Recovery +1 ≪Deck≫＞.
fn on_deletion(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    if let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SECA_MINUS)? {
        ops.push(Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::SecurityAttack(-1),
            duration: until_their_turn_end(ctx),
        });
    }
    if ops.is_empty() {
        return recover_if_low(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| recover_if_low(ctx)))
}

fn recover_if_low(ctx: &Ctx) -> RunResult {
    Ok(if ctx.game.security_len(ctx.controller) <= 2 {
        Outcome::Sequence(vec![Op::ToSecurityFromDeck {
            player: ctx.controller,
            n: 1,
        }])
    } else {
        Outcome::Nothing
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT19-032",
    name: "エアドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MYTHICAL_BEAST],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Give 1 of your opponent's Digimon ＜Security A. -1＞ until the end of their turn. Then, if you have 2 or fewer security cards, ＜Recovery +1 ≪Deck≫＞.",
            "【消滅時】相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫を与える。その後、自分のセキュリティが2枚以下なら、≪リカバリー+1《デッキ》≫。",
            "【消滅時】在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》。之後，若我方安全區卡片在2張以下，《復活+1《卡組》》。",
            "【消灭时】直到对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》效果。此后，若我方持有的安防卡牌不多于2张，则《恢复+1〈卡组〉》。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Option that deletes iid 1 (drives the [On Deletion]).
    static OPP_DELETE: CardDef = CardDef {
        number: "T-OD",
        name: "OppDelmon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn inherited_grants_barrier() {
        let reg = Registry::new(vec![&CARD, &SRC]);
        let mut g = Game::new();
        g.next_iid = 30;
        // Airdramon buried under a Yellow Lv.5 top so its inherited ＜Barrier＞ is live on the carrier.
        g.players[0].battle.push(inst(1, &["BT19-032", "T-SRC"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Barrier),
            "the carrier gained inherited ＜Barrier＞"
        );
    }

    // [On Deletion] with ≤2 security: grant ＜Security A. -1＞ AND ＜Recovery +1 ≪Deck≫＞.
    #[test]
    fn on_deletion_seca_minus_and_recovery_when_low_security() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_DELETE, &SRC]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        // memory in p1's favour (0, not +5) so p1's turn stays — a +memory leaves p1 at a deficit,
        // flipping to p0's turn after the option (p0 draws, and the ThisTurn ＜SecA-1＞ grant expires).
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-032"])); // deletion target
        g.players[0].deck = vec!["T-SRC".into()]; // the ＜Recovery＞ card
        g.players[0].security = vec![SecCard::down("T-SRC".into())]; // 1 ≤ 2 → recovery fires
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                // Retain each gate in the default pending order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 9, Property::SecurityAttack(-1)),
            "opp Digimon gained ＜Security A. -1＞"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "＜Recovery +1＞ added a security card"
        );
        assert!(
            c.players[0].deck.is_empty(),
            "the recovery card came off the deck top"
        );
    }

    // [On Deletion] with >2 security: ＜Recovery＞ does NOT fire.
    #[test]
    fn on_deletion_no_recovery_when_high_security() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_DELETE, &SRC]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        // memory in p1's favour (0, not +5) so p1's turn stays — a +memory leaves p1 at a deficit,
        // flipping to p0's turn after the option (p0 draws, and the ThisTurn ＜SecA-1＞ grant expires).
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT19-032"]));
        g.players[0].deck = vec!["T-SRC".into()];
        g.players[0].security = vec![
            SecCard::down("T-SRC".into()),
            SecCard::down("T-SRC".into()),
            SecCard::down("T-SRC".into()),
        ]; // 3 > 2 → no recovery
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        g.players[1].hand = vec!["T-OD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                // Retain each gate in the default pending order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            3,
            "no recovery while >2 security"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-SRC"),
            "deck top stayed"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }
}
