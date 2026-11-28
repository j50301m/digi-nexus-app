//! BT23-019 Gekomon（ゲコモン） — Digimon / Blue / Lv.4 / DP 4000 / play 4 / Champion / Virus /
//!   [Amphibian][CS].
//! Digivolve: Blue Lv.3: Cost 2.
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[CS] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] Trash any 2 digivolution cards from your opponent's Digimon.
//! [Inherited]
//!   ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! [Security] (none)
//! Q&A: (no official Q&A)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_019::TRASH_PICK;

/// `[On Play]`/`[When Digivolving]`: trash any 2 opponent digivolution cards (may cross Digimon).
fn trash_two_opponent_digivolution_cards(ctx: &Ctx) -> RunResult {
    // Flatten every opponent Digimon's under-cards: (iid, stack_index, card face).
    let mut cands: Vec<(Iid, usize, CardId)> = Vec::new();
    for iid in ctx.all_digimons(Filter::opponent_digimon()) {
        let Some(inst) = ctx.game.instance(&iid) else {
            continue;
        };
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            cands.push((iid.clone(), si, source_id.to_string()));
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing); // nothing to trash
    }
    // "any 2" — do-what-you-can: trash min(2, total).
    let want = u8::try_from(cands.len().min(2)).unwrap_or(2);
    let picked = ctx.choose_under_locations_prompt(
        &cands
            .iter()
            .map(|&(ref host, position, _)| (host.clone(), position))
            .collect::<Vec<_>>(),
        (want, want),
        &TRASH_PICK,
    )?;
    // Group the picked positions per instance → ONE TrashDigivolutionAt per Digimon.

    let ops: Vec<Op> = Simultaneous::TrashDigivolution(DigivolutionTrash::Chosen {
        cards: picked,
        count: None,
    })
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT23-019",
    name: "ゲコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AMPHIBIAN, crate::TypeTrait::CS],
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
            "[On Play] [When Digivolving] Trash any 2 digivolution cards from your opponent's Digimon.",
            "【登場時】【進化時】相手のデジモンの進化元を選んで2枚破棄する。",
            "【登場時】【進化時】選擇並廢除2張對方數碼寶貝的進化元卡。",
            "【登场时】【进化时】选择并丢弃对方数码宝贝的2张进化源。",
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
                run: |ctx| trash_two_opponent_digivolution_cards(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| trash_two_opponent_digivolution_cards(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static U3: CardDef = CardDef {
        number: "T-U3",
        name: "Under3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"CS")
        );
    }

    // [On Play]: the 2 trashed digivolution cards may cross two different opponent Digimon.
    #[test]
    fn on_play_trashes_two_across_different_digimon() {
        let reg = Registry::new(vec![&CARD, &U3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-019".into()];
        // Two opponent Digimon, each with ONE under-card.
        g.players[1].battle.push(inst(10, &["T-U3", "T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-U3", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        for iid in [10, 11] {
            let stack = &c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == iid)
                .expect("opp")
                .stack();
            assert_eq!(stack.len(), 1, "one under-card trashed from each Digimon");
        }
        assert_eq!(
            c.players[1]
                .trash
                .iter()
                .filter(|t| t.as_str() == "T-U3")
                .count(),
            2,
            "both trashed under-cards reached the opponent's trash"
        );
    }

    // Do-what-you-can: only 1 digivolution card in total → trash that 1.
    #[test]
    fn on_play_trashes_one_when_only_one_available() {
        let reg = Registry::new(vec![&CARD, &U3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-019".into()];
        g.players[1].battle.push(inst(10, &["T-U3", "T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"])); // no under-card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let stack = &c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp")
            .stack();
        assert_eq!(
            stack.len(),
            1,
            "the single available under-card was trashed"
        );
    }

    // [When Digivolving]: the identical trash-2 body, driven via Action::Digivolve.
    #[test]
    fn when_digivolving_trashes_two_across_different_digimon() {
        static SRC3: CardDef = CardDef {
            number: "T-SRC3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &U3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].hand = vec!["BT23-019".into()];
        g.players[0].deck = vec!["T-U3".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-U3", "T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-U3", "T-OPP"]));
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        for iid in [10, 11] {
            let stack = &c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == iid)
                .expect("opp")
                .stack();
            assert_eq!(stack.len(), 1, "one under-card trashed from each Digimon");
        }
    }

    // Inherited ＜Blocker＞: live while Gekomon is a digivolution card.
    #[test]
    fn inherited_blocker() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-019", "T-CARR"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "inherited ＜Blocker＞"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Blocker);
    }
}
