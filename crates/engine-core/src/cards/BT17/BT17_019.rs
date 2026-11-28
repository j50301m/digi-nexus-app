//! BT17-019 Gabumon（ガブモン） — Digimon / Blue / Lv.3 / DP 1000 / play cost 3 / Rookie / Data / [Reptile].
//! Digivolve: Blue·Red Lv.2: Cost 0.
//! Effect: [Special Digivolution Condition] [Digivolve] [Tsunomon]: Cost 0
//!         [Start of Your Main Phase] If you have a Tamer with [Matt Ishida] in its name, ＜Draw 1＞.
//! Inherited: [End of Your Turn] This Digimon and another of your Digimon may DNA digivolve into a
//!            Digimon card in the hand.
//! Security: (none)
//!
//! References: Q2748-2750.

use crate::card_query::catalog::bt17_019 as query;
use crate::cards::prelude::*;

/// Whether the controller has a battle-area Tamer with [Matt Ishida] in its name.
fn has_matt_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
            && ctx.matches_name(&i.iid(), &query::NAME_CONTAINS_1)
    })
}

fn start_main_draw(ctx: &Ctx) -> RunResult {
    if !has_matt_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-019",
    name: "ガブモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 0,
            name_exact: Some("ツノモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] This Digimon and another of your Digimon may DNA digivolve into a Digimon card in the hand.",
                "【自分のターン終了時】このデジモンと他の自分のデジモンで、手札のデジモンカードにジョグレス進化できる。",
                "【我方回合結束時】使用此數碼寶貝和我方其他數碼寶貝，可以合體進化成手牌中的數碼寶貝卡。",
                "【我方的回合结束时】可以将此数码宝贝和我方的其它数码宝贝合步进化成手牌中的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If you have a Tamer with [Matt Ishida] in its name, ＜Draw 1＞.",
                "【自分のメインフェイズ開始時】名称に「石田ヤマト」を含む自分のテイマーがいるなら、≪1ドロー≫。",
                "【我方主要階段開始時】若場上存在我方名稱包含「石田大和」的馴獸師，《1抽》。",
                "【我方的主要阶段开始时】若我方场上存在名称中包含“石田大和”的驯兽师，则《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_main_draw(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_turn_granted_dna(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MATT: CardDef = CardDef {
        number: "T-MATT",
        name: "石田ヤマト",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "八神太一",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase] with a [Matt Ishida] Tamer → ＜Draw 1＞.
    #[test]
    fn start_main_draws_with_matt() {
        let reg = Registry::new(vec![&CARD, &MATT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-019"]));
        g.players[0].battle.push(inst(2, &["T-MATT"]));
        g.players[0].deck = vec!["BT17-019".into(), "BT17-019".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        // Advance into the Main phase → the [Start of Your Main Phase] box fires.
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before + 1,
            "drew 1 with Matt"
        );
    }

    // No [Matt Ishida] Tamer → no draw.
    #[test]
    fn no_matt_no_draw() {
        let reg = Registry::new(vec![&CARD, &OTHER_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-019"]));
        g.players[0].battle.push(inst(2, &["T-OT"]));
        g.players[0].deck = vec!["BT17-019".into(), "BT17-019".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before,
            "no draw without Matt"
        );
    }

    // box1 inherited [End of Your Turn]: Gabumon + another own Digimon DNA digivolve into a hand
    // card — via `common::end_of_turn_granted_dna`.
    #[test]
    fn end_of_turn_grants_dna_into_hand_card() {
        // The inherited box is only live while BT17-019 sits BURIED (not the stack top, §4-3-3).
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static PARTNER: CardDef = CardDef {
            number: "T-PART",
            name: "Partnermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static DNARES: CardDef = CardDef {
            number: "T-DNARES",
            name: "DnaResultmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue, Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            // Left slot matches the host's EFFECTIVE (top-of-stack) identity `T-TOP` (Blue Lv.4).
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: Some(Color::Blue),
                    level: Some(4),
                },
                right: DnaSourceSpec {
                    color: Some(Color::Green),
                    level: Some(3),
                },
                cost: 0,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP, &PARTNER, &DNARES]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0; // memory already settled — Pass opens the [End of Your Turn] window
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT17-019", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-PART"]));
        g.players[0].hand = vec!["T-DNARES".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1, 2])))), // hand target + host + partner
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DNARES")),
            "the granted DNA digivolve produced the hand result on the field"
        );
        assert!(
            c.players[0].hand.iter().all(|x| x != "T-DNARES"),
            "the DNA result left the hand"
        );
    }
}
