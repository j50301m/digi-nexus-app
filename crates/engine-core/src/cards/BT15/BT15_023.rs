//! BT15-023 Coelamon（シーラモン） — Digimon / Blue / Lv.4 / DP 5000 / play 4 / digivolve Blue 2 from Lv.3
//! Traits: Ancient Fish · Form Champion · Attribute Data
//! [Effect]
//!   [On Play] Trash the bottom 2 digivolution cards of 1 of your opponent's Digimon. Then, if your
//!     opponent has no Digimon with digivolution cards, gain 1 memory.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2506 — the [On Play] effect ACTIVATES even when the opponent has no Digimon in their battle
//!   area (the "then" gain-memory resolves: no opponent Digimon → none have digivolution cards).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_023::TRASH_PICK;

fn on_play(ctx: &Ctx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    if let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &TRASH_PICK)?
        .first()
        .cloned()
    {
        return Ok(Outcome::then_sequence(
            vec![Op::TrashBottomDigivolution {
                iid,
                count: Declared::Fixed(2),
            }],
            |ctx, _| after_trash(ctx),
        ));
    }
    after_trash(ctx)
}

fn after_trash(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .any(|iid| digivolution_card_count(ctx.game, iid) > 0)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-023",
    name: "シーラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ANCIENT_FISH],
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
            "[On Play] Trash the bottom 2 digivolution cards of 1 of your opponent's Digimon. Then, if your opponent has no Digimon with digivolution cards, gain 1 memory.",
            "【登場時】相手のデジモン1体の進化元を下から2枚破棄する。その後、進化元を持つ相手のデジモンがいないなら、メモリー+1。",
            "【登場時】從下面廢除對方1隻數碼寶貝的進化元卡2張。之後，若場上不存在對方持有進化元的數碼寶貝，記憶體+1。",
            "【登场时】丢弃对方1只数码宝贝最下方的2张进化源。此后，若对方场上不存在持有进化源的数码宝贝，则内存值+1。",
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
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash the bottom 2 dv cards; the lone opp Digimon now has 0 dv cards → gain memory.
    #[test]
    fn trashes_bottom_two_then_gains_memory() {
        let reg = Registry::new(vec![&CARD, &UNDER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-023".into()];
        g.players[1]
            .battle
            .push(inst(20, &["T-UND", "T-UND", "T-OPP"])); // 2 dv cards
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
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
            "both bottom dv cards trashed"
        );
        // PlayFromHand paid the cost-4 play before the box: 4 − 4 + 1 = 1.
        assert_eq!(
            crate::memory_from(c, 0),
            before_mem - 4 + 1,
            "gained 1 memory (no dv cards remain)"
        );
    }

    // Q2506: no opponent Digimon → still gain memory.
    #[test]
    fn gains_memory_when_opponent_has_no_digimon() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 4;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-023".into()];
        let before_mem = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        // PlayFromHand paid the cost-4 play before the box: 4 − 4 + 1 = 1.
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before_mem - 4 + 1,
            "gained 1 memory"
        );
    }
    #[test]
    fn actual_remaining_sources_control_memory_even_after_partial_trash() {
        let reg = Registry::new(vec![&CARD, &UNDER, &OPP]);
        for protected in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.memory = 4;
            g.next_iid = 50;
            g.players[0].hand = vec![CARD.number.into()];
            let mut foe = inst(20, &["T-UND", "T-OPP"]);
            if protected {
                foe.buffs_mut().push(Buff::rule(
                    BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
                    crate::DurationData::ThisTurn,
                ));
            }
            g.players[1].battle.push(foe);
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            assert_eq!(e.answer_choice(Answer::Iids(vec![20])), StepResult::Idle);
            assert_eq!(
                e.committed().players[1].battle[0].stack().len(),
                if protected { 2 } else { 1 }
            );
            assert_eq!(
                e.committed().memory,
                if protected { 0 } else { 1 },
                "actual empty sources, not complete(2), controls the independent gain"
            );
        }
    }
}
