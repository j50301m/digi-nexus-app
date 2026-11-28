//! BT4-088 DanDevimon（ダンデビモン） — Purple Digimon, Lv.6, DP 12000, play cost 12, Mega, [Fallen Angel], Virus.
//! Digivolve: cost 4 from a Lv.5 Purple.
//! Effect: [Opponent's Turn][Once Per Turn] When a card is removed from your security stack, trash
//!           the top card of your opponent's security stack.
//!         [On Deletion] Your opponent trashes 2 cards in their hand.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1235, Q1236, Q1238, §13.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_088::OPP_TRASH_PICK;

fn on_security_removed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "removed from YOUR security stack"
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    // Q1236: the OPPONENT chooses which 2 of their own hand cards to trash.
    let indices = ctx.pick_cards_for_prompt(opp, opp, CardZone::Hand, 2, 2, &OPP_TRASH_PICK)?;
    if indices.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashFromHand {
        player: opp,
        indices,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-088",
    name: "ダンデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn][Once Per Turn]",
                "【相手のターン】［ターンに1回］",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn][Once Per Turn] When a card is removed from your security stack, trash the top card of your opponent's security stack.",
                "【相手のターン】［ターンに1回］自分のセキュリティが減ったとき、相手のセキュリティを上から1枚破棄する。",
                "【對方回合】［每回合1次］我方安全區卡片減少時，從對方安全區最上面廢除1張卡片。",
                "【对方的回合】[每回合1次]当我方的安防卡牌减少时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Your opponent trashes 2 cards in their hand.",
                "【消滅時】相手は、相手の手札を2枚破棄する。",
                "【消滅時】對方廢除2張對方手牌的卡片。",
                "【消灭时】对方丢弃其2张手牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_security_removed(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SECCARD: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static HANDCARD: CardDef = CardDef {
        number: "T-HAND",
        name: "Handmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    fn delete_one(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(t),
        }]))
    }
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killer",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| delete_one(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn]: p1 attacks p0 and checks p0's security (removing a card) → DanDevimon (p0's)
    // trashes the top of p1's security stack.
    #[test]
    fn trashes_opponent_security_on_own_security_removed() {
        let reg = Registry::new(vec![&CARD, &SECCARD, &ATK]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn (the attacker / opponent of p0)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0].battle.push(stack_of(1, &["BT4-088"])); // p0's DanDevimon
        g.players[0].security = vec!["T-SEC".into()]; // p0's security (gets checked)
        g.players[1].battle.push(stack_of(10, &["T-ATK"])); // p1's attacker (9000)
        g.players[1].security = vec!["T-SEC".into(), "T-SEC".into()]; // p1's security to trash from
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "DanDevimon trashed the top of the opponent's security"
        );
    }

    // [On Deletion] (Q1236): when DanDevimon is deleted, its OPPONENT trashes 2 cards from hand,
    // chosen by the opponent. DanDevimon is p1's, so its opponent is p0 — p0 trashes from p0's own
    // hand and p0 is the chooser. (p0 also uses the KILLER option here, so p0 carries the extra
    // hand cards that survive the option's own removal.)
    #[test]
    fn on_deletion_opponent_trashes_two_from_hand() {
        let reg = Registry::new(vec![&CARD, &HANDCARD, &KILLER]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        // p0 holds KILLER (consumed by UseOption) + 3 spare hand cards to trash from afterwards.
        g.players[0].hand = vec![
            "T-KILL".into(),
            "T-HAND".into(),
            "T-HAND".into(),
            "T-HAND".into(),
        ];
        // p1's DanDevimon is the (sole) opponent target; deleting it makes p1's opponent (p0) trash.
        g.players[1].battle.push(stack_of(10, &["BT4-088"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut chooser_seen = None;
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseCards { .. } => {
                    chooser_seen = Some(d.chooser);
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            chooser_seen,
            Some(0),
            "DanDevimon's OPPONENT (p0) chooses (Q1236)"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "2 of p0's 3 spare hand cards trashed"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-HAND").count(),
            2
        );
    }
}
