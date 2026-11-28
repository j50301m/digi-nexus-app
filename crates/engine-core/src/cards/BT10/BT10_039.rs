//! BT10-039 Taomon（タオモン） — Yellow Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Wizard], Data.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: [When Digivolving] You may use 1 Option card with [Plug-In] in its name from your hand
//!         without meeting its color requirements and without paying its cost.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]`: a §15-9 "you may use 1 [Plug-In]-name Option from your HAND
//!   without paying its cost or meeting its colour requirements". Candidates = hand Option cards with
//!   [Plug-In] in their name (`name_contains`, alias-aware); labeled yes/no gate then the labeled pick
//!   → `Op::UseOptionFree { Hand, used_to_security: false, waive_color: true }` (M13: the §4-22 colour
//!   gate is WAIVED by this effect — a colour-failing [Plug-In] is still usable; the used Option goes
//!   to trash per §9-1-5). Hand-only (the text says "from your hand"), so NOT the shared under-Tamer scan.

use crate::card_query::catalog::bt10_039 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_039::USE_GATE;
use crate::decision::prompt::catalog::bt10_039::USE_PICK;

fn plug_in_option(d: LiveCard<'_>) -> bool {
    d.is_option_card() && d.matches_option_name(&query::PRINTED_1)
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "from your hand … without meeting its color requirements" — hand-only candidates filtered ONLY
    // by name + Option type (the §4-22 colour gate is WAIVED by this effect via the op's
    // `waive_color`, so a colour-failing [Plug-In] is still a candidate — `option_usable_free` would
    // wrongly exclude it).
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(plug_in_option))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&USE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx.pick_from_cards_prompt(opts, 1, 1, &USE_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some((hand_idx, _)) = cands.get(j).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::UseOptionFree {
            player: p,
            source: OptionUseSource::Hand(hand_idx),
            payment: Payment::WithoutPaying,
            used_to_security: false,
            waive_color: true, // M13: "without meeting its color requirements"
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-039",
    name: "タオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may use 1 Option card with [Plug-In] in its name from your hand without meeting its color requirements and without paying its cost.",
            "【進化時】自分の手札から、名称に「プラグイン」を含むオプションカード1枚を色条件を無視してコストを支払わずに使用できる。",
            "【進化時】從我方手牌中，1張名稱包含「外掛程式」的行動卡可無視顏色條件且不需耗費消耗值即可使用。",
            "【进化时】可以从我方的手牌中，无视颜色条件且不支付费用使用1张名称中包含“插件”的选项卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Plug-In] Option whose [Main] draws 1 (the on-use canary). RED colour, so a yellow field
    // can't normally use it — the effect WAIVES the colour requirement.
    static PLUGIN: CardDef = CardDef {
        number: "T-PLUG",
        name: "攻撃プラグインV",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: gate yes → pick the [Plug-In] → it is used for free (its [Main] draws),
    // colour requirement waived, then it goes to the trash (§9-1-5).
    #[test]
    fn when_digivolving_uses_plug_in_for_free() {
        let reg = Registry::new(vec![&CARD, &SRC4, &PLUGIN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-SRC4"])];
        // hand: Taomon (idx 0 to digivolve) + a red [Plug-In] Option.
        g.players[0].hand = vec!["BT10-039".into(), "T-PLUG".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // §8-1-3 + the Option's draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLUG"),
            "the used [Plug-In] Option was trashed (§9-1-5)"
        );
        // hand: Taomon digivolved away, Plug-In used; +1 §8-1-3 +1 from the Option = 2 fillers.
        assert_eq!(
            c.players[0].hand.iter().filter(|x| *x == "T-FILL").count(),
            2,
            "drew 1 (digivolve) + 1 (the Option's [Main])"
        );
    }

    // No [Plug-In] in hand → nothing offered.
    #[test]
    fn no_plug_in_does_nothing() {
        let reg = Registry::new(vec![&CARD, &SRC4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-SRC4"])];
        g.players[0].hand = vec!["BT10-039".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::Idle, "no [Plug-In] → no decision");
    }
}
