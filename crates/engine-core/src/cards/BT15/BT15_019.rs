//! BT15-019 Crabmon（ガニモン） — Digimon / Blue / Lv.3 / DP 2000 / play 3 / digivolve Blue 0 from Lv.2
//! Traits: Crustacean · Form Rookie · Attribute Data
//! [Effect]
//!   [On Play] Trash the bottom digivolution card of 1 of your opponent's Digimon. Then, if your
//!     opponent has no Digimon with digivolution cards, ＜Draw 1＞.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2504 — the [On Play] effect ACTIVATES even when the opponent has no Digimon in their battle
//!   area (the "then" draw resolves: with no opponent Digimon, none have digivolution cards → draw).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_019::TRASH_PICK;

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
                count: Declared::Fixed(1),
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
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-019",
    name: "ガニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::CRUSTACEAN],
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
            "[On Play] Trash the bottom digivolution card of 1 of your opponent's Digimon. Then, if your opponent has no Digimon with digivolution cards, ＜Draw 1＞.",
            "【登場時】相手のデジモン1体の進化元を下から1枚破棄する。その後、進化元を持つ相手のデジモンがいないなら、≪1ドロー≫。",
            "【登場時】從最下面廢除對方1隻數碼寶貝的進化元卡1張。之後，若場上不存在對方持有進化元的數碼寶貝，《1抽》。",
            "【登场时】丢弃对方1只数码宝贝最下方的1张进化源。此后，若对方场上不存在持有进化源的数码宝贝，则《抽1张卡》。",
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
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash the bottom dv card; the lone opp Digimon now has 0 dv cards → draw 1.
    #[test]
    fn trashes_bottom_then_draws_when_no_dv_remain() {
        let reg = Registry::new(vec![&CARD, &UNDER, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-019".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(20, &["T-UND", "T-OPP"])); // 1 dv card
        let before_hand = g.players[0].hand.len();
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
            "the bottom dv card was trashed"
        );
        // hand: played Crabmon (−1) then drew 1 (the victim has 0 dv cards now) → net unchanged.
        assert_eq!(
            c.players[0].hand.len(),
            before_hand,
            "drew 1 after the trash left 0 dv cards"
        );
    }

    // Q2504: no opponent Digimon at all → the draw still happens (no Digimon has digivolution cards).
    #[test]
    fn draws_when_opponent_has_no_digimon() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-019".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "drew the deck top"
        );
    }

    // A Digimon still has a dv card after the trash → no draw.
    #[test]
    fn no_draw_when_a_digimon_still_has_dv_cards() {
        let reg = Registry::new(vec![&CARD, &UNDER, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-019".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(20, &["T-UND", "T-OPP"])); // will be trashed to 0
        g.players[1].battle.push(inst(21, &["T-UND", "T-OPP"])); // still has a dv card after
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
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "iid 21 still has a dv card → no draw"
        );
    }
}
