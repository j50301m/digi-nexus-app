//! BT15-028 Divermon（ハンギョモン） — Digimon / Blue / Lv.5 / DP 7000 / play 6 / digivolve Blue 3 from Lv.4
//! Traits: Aquabeast · Form Ultimate · Attribute Data
//! [Effect]
//!   [On Play] Trash the bottom 3 digivolution cards of 1 of your opponent's Digimon. Then, if your
//!     opponent has no Digimon with digivolution cards, you may play 1 blue Tamer card from your hand
//!     without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2513 — the [On Play] effect ACTIVATES even when the opponent has no Digimon in their battle
//!   area (the "then" free-play resolves: no opponent Digimon → none have digivolution cards).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_028::TRASH_PICK;

/// `iid`'s digivolution-card count (cards under the top). 0 for an unknown iid.
fn dv_count(game: Board<'_>, iid: Iid) -> usize {
    game.instance(&iid)
        .map(|i| i.digivolution_len())
        .unwrap_or(0)
}

fn blue_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer && d.printed_colors().contains(&Color::Blue)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    let Some(victim) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TRASH_PICK)?
        .first()
        .cloned()
    else {
        return play_after_trashing(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashBottomDigivolution {
            iid: victim,
            count: Declared::Fixed(3),
        }],
        |ctx, _| play_after_trashing(ctx),
    ))
}

fn play_after_trashing(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .any(|iid| dv_count(ctx.game, iid) > 0)
    {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_step(ctx, &[Zone::Hand], blue_tamer)
}

pub static CARD: CardDef = CardDef {
    number: "BT15-028",
    name: "ハンギョモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUABEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Trash the bottom 3 digivolution cards of 1 of your opponent's Digimon. Then, if your opponent has no Digimon with digivolution cards, you may play 1 blue Tamer card from your hand without paying the cost.",
            "【登場時】相手のデジモン1体の進化元を下から3枚破棄する。その後、進化元を持つ相手のデジモンがいないなら、自分の手札から、青のテイマーカード1枚をコストを支払わずに登場できる。",
            "【登場時】從下面廢除對方1隻數碼寶貝的進化元卡3張。之後，若場上不存在對方持有進化元的數碼寶貝，從我方手牌中，1張藍色馴獸師卡不需耗費消耗值即可登場。",
            "【登场时】丢弃对方1只数码宝贝最下方的3张进化源。此后，若对方场上不存在持有进化源的数码宝贝，则可以从我方的手牌中，不支付费用登场1张蓝色驯兽师卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTMR",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash 3 bottom dv cards → no dv cards remain → free-play the blue Tamer.
    #[test]
    fn trashes_three_then_free_plays_blue_tamer() {
        let reg = Registry::new(vec![&CARD, &UNDER, &OPP, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-028".into(), "T-BTMR".into()];
        g.players[1]
            .battle
            .push(inst(20, &["T-UND", "T-UND", "T-UND", "T-OPP"])); // 3 dv cards
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(
                        e.game().players[1].battle[0].stack(),
                        vec!["T-OPP".to_string()],
                        "the three sources are actually trashed before the play question"
                    );
                    assert_eq!(e.game().players[1].trash.len(), 3);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .unwrap()
                .stack(),
            vec!["T-OPP".to_string()],
            "all 3 bottom dv cards trashed"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BTMR")),
            "blue Tamer played"
        );
        // Only Divermon's own cost-6 play was paid; the blue Tamer was free: 5 − 6 = −1.
        assert_eq!(
            crate::memory_from(c, 0),
            before_mem - 6,
            "the Tamer was played for free (only Divermon's cost paid)"
        );
    }

    // A Digimon still has dv cards → the free-play is not offered.
    #[test]
    fn no_free_play_when_dv_cards_remain() {
        let reg = Registry::new(vec![&CARD, &UNDER, &OPP, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-028".into(), "T-BTMR".into()];
        // 4 dv cards — trashing 3 leaves 1.
        g.players[1]
            .battle
            .push(inst(20, &["T-UND", "T-UND", "T-UND", "T-UND", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_yesno = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_yesno = true;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_yesno = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !saw_yesno,
            "the free-play gate is not offered while a dv card remains"
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BTMR")),
            "the blue Tamer stayed in hand"
        );
    }
}
