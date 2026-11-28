//! BT7-011 BurningGreymon（ヴリトラモン） — digimon / red / Lv.4 / DP 6000 / play 6 / Hybrid / Variable / [Dark Dragon].
//! Digivolve: colors red; cost 3; level 3.
//! Digivolve: colors red; cost 1; level 4.
//! Effect: 手札のこのカードは、赤の自分のテイマーを赤のLv.3のデジモンとして扱い進化コスト2で進化できる。【進化時】このデジモンの進化元に、特徴に「ハイブリッド体」を持つカードか「神原拓也」があるとき、DP4000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::bt7_011 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_011::DELETE_PICK;

/// "a card with [Hybrid] in its traits or [Takuya Kanbara] is in this Digimon's digivolution cards":
/// scan the under-stack (every stack card below the top) of `me`.
fn qualifying_digivolution_card(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            crate::card_query::catalog::bt7_011::TRAIT_EXACT_1.matches(&d)
                || query::NAME_EXACT_TAKUYA_KANBARA.matches(&d)
        })
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !qualifying_digivolution_card(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT7-011",
    name: "ヴリトラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    // The engine's `Attribute` enum has no `Variable` (Frontier Hybrid attribute) — the spirit
    // cards model it as `Unknown`, like BT4-011/013.
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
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
            colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::DARK_DRAGON],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Red),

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
            "[When Digivolving] If a card with [Hybrid] in its traits or [Takuya Kanbara] is in this Digimon's digivolution cards, delete 1 of your opponent's Digimon with 4000 DP or less.",
            "【進化時】このデジモンの進化元に、特徴に「ハイブリッド体」を持つカードか「神原拓也」があるとき、DP4000以下の相手のデジモン1体を消滅させる。",
            "【進化時】此數碼寶貝的進化元中，有擁有「混合體」特徵的卡片或「神原拓也」時，消滅對方1隻DP值4000以下的數碼寶貝。",
            "【进化时】当此数码宝贝的进化源中存在拥有“混合体”特征的卡牌或“神原拓也”时，消灭对方1只DP不高于4000的数码宝贝。",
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

    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "神原拓也",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTMR",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIGFOE: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // M1: spirit-evolve onto a red Tamer for the FIXED memory cost of 2 (not the printed Lv.3 cost
    // of 3). The Tamer (named [Takuya Kanbara]) becomes a digivolution card, so `[When Digivolving]`
    // sees a qualifying card and deletes the ≤4000 foe (the 7000 one is out of range).
    #[test]
    fn spirit_evolves_for_memory_2_and_deletes() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &FOE, &BIGFOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-RTMR"]));
        g.players[0].hand = vec!["BT7-011".into()];
        g.players[0].deck = vec!["T-RTMR".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"])); // 4000 — deletable
        g.players[1].battle.push(inst(11, &["T-BIG"])); // 7000 — out of range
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&11),
                        "the 7000 foe is out of the ≤4000 scope"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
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
            vec!["T-RTMR".to_string(), "BT7-011".to_string()]
        );
        assert_eq!(
            crate::memory_from(c, 0),
            3,
            "5 memory − 2 fixed spirit cost"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤4000 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "7000 foe survives"
        );
    }

    // A red Hybrid can't Spirit-Evolve onto a BLUE Tamer.
    #[test]
    fn cannot_spirit_evolve_onto_blue_tamer() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-BTMR"]));
        g.players[0].hand = vec!["BT7-011".into()];
        let reader = crate::sim::Reader::new(&g, &reg);
        assert!(
            !reader.can_digivolve(0, 0, 1),
            "a red Hybrid can't Spirit-Evolve onto a BLUE Tamer"
        );
    }
}
