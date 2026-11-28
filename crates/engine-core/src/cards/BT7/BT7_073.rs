//! BT7-073 KaiserLeomon（カイザーレオモン） — Purple Digimon, Lv.4, DP 6000, play cost 6, Hybrid, [Cyborg], Variable.
//! Digivolve: Purple Lv.3: Cost 3 / Purple Lv.4: Cost 1.
//! Effect: You may digivolve this card from your hand onto one of your purple Tamers as if the Tamer
//!         is a level 3 purple Digimon for a memory cost of 2.
//!         [When Digivolving] If a card with [Hybrid] in its traits or [Koichi Kimura] is in this
//!         Digimon's digivolution cards, this Digimon gains ＜Retaliation＞ until the end of your
//!         opponent's next turn. (When this Digimon is deleted after losing a battle, delete the
//!         Digimon it was battling.)
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1158, Q1635.

use crate::card_query::catalog::bt7_073 as query;
use crate::cards::prelude::*;

/// "a card with [Hybrid] in its traits or [Koichi Kimura] is in this Digimon's digivolution cards":
/// scan the under-stack (every stack card below the top) of `me`. (BT7-011 idiom.)
fn qualifying_digivolution_card(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            crate::card_query::catalog::bt7_073::TRAIT_EXACT_1.matches(&d)
                || query::NAME_EXACT_KOICHI_KIMURA.matches(&d)
        })
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !qualifying_digivolution_card(ctx, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![me],
        keyword: Kw::Retaliation,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-073",
    name: "カイザーレオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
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
            colors: &[Color::Purple],
            level: Some(4),
            cost: 1,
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
    traits: &[crate::TypeTrait::CYBORG],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Purple),

        cost: SpiritCost::Memory(2),
        names: &[],

        ..SpiritEvolution::EMPTY
    }],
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
            "[When Digivolving] If a card with [Hybrid] in its traits or [Koichi Kimura] is in this Digimon's digivolution cards, this Digimon gains ＜Retaliation＞ until the end of your opponent's next turn. (When this Digimon is deleted after losing a battle, delete the Digimon it was battling.)",
            "【進化時】このデジモンの進化元に、特徴に「ハイブリッド体」を持つカードか「木村輝一」があるとき、次の相手のターン終了時まで、このデジモンは≪道連れ≫（バトルでこのデジモンだけが消滅したとき、バトルした相手のデジモンを消滅させる）を得る。",
            "【進化時】此數碼寶貝的進化元中，有擁有「混合體」特徵的卡片或「木村輝一」時，在下一個對方回合結束前，此數碼寶貝獲得《同行》（在戰鬥中只有此數碼寶貝消滅時，也消滅對方與其戰鬥的數碼寶貝）。",
            "【进化时】当此数码宝贝的进化源中存在拥有“混合体”特征的卡牌或“木村辉一”时，直到下个对方的回合结束时为止，此数码宝贝获得《同归于尽》（当在战斗中仅有此数码宝贝被消灭时，同时消灭参与战斗的对方数码宝贝）效果。",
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

    static PURPLE_TAMER: CardDef = CardDef {
        number: "T-PTMR",
        name: "木村輝一",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A plain purple Lv.3 Digimon source with no [Hybrid] trait / Koichi name (the condition fails).
    static PLAIN3: CardDef = CardDef {
        number: "T-P3",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g
    }

    // M1: spirit-evolve onto a purple Tamer (named [Koichi Kimura]) for the FIXED memory cost of 2
    // (not the printed Lv.3 cost of 3). The Tamer becomes a digivolution card, so `[When
    // Digivolving]` sees a qualifying card → KaiserLeomon gains ＜Retaliation＞.
    #[test]
    fn spirit_evolves_for_memory_2_and_gains_retaliation() {
        let reg = Registry::new(vec![&CARD, &PURPLE_TAMER]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-PTMR"]));
        g.players[0].hand = vec!["BT7-073".into()];
        g.players[0].deck = vec!["T-PTMR".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let stacked = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("stack");
        assert_eq!(
            stacked.stack(),
            vec!["T-PTMR".to_string(), "BT7-073".to_string()]
        );
        assert_eq!(
            crate::memory_from(c, 0),
            3,
            "5 memory − 2 fixed spirit cost"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Retaliation),
            "Koichi Kimura under-card → ＜Retaliation＞ granted"
        );
    }

    // [When Digivolving] condition fails: digivolve from a plain purple Lv.3 Digimon (no [Hybrid]
    // trait / Koichi name in the digivolution cards) → no ＜Retaliation＞.
    #[test]
    fn no_retaliation_without_qualifying_card() {
        let reg = Registry::new(vec![&CARD, &PLAIN3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-P3"]));
        g.players[0].hand = vec!["BT7-073".into()];
        g.players[0].deck = vec!["T-P3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::Retaliation),
            "no [Hybrid]/Koichi under-card → no ＜Retaliation＞"
        );
    }
}
