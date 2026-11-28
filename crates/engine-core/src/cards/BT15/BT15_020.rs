//! BT15-020 Gabumon（ガブモン） — Digimon / Blue / Lv.3 / DP 1000 / play 3 / digivolve Blue 0 from Lv.2
//! Traits: Reptile · Form Rookie · Attribute Data
//! [Special Digivolution Condition] [Digivolve] [Tsunomon]: Cost 0
//! [Effect]
//!   [Start of Your Main Phase] 1 of your Digimon gains ＜Blocker＞ until the end of your opponent's
//!     turn. Then, if you have a Tamer with [Matt Ishida] in its name, ＜Draw 1＞.
//! [Inherited] [When Attacking] [Once Per Turn] ＜Draw 1＞. (Draw 1 card from your deck.)
//! [Security] (none)
//!
//! - inherited `[When Attacking][OPT]` ＜Draw 1＞: a self-trigger drawing 1 when the carrier attacks.

use crate::card_query::catalog::bt15_020 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_020::BLOCKER_PICK;

/// "a Tamer with [Matt Ishida] in its name in play" (controller's field).
fn has_matt_ishida(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
            && ctx.matches_name(&inst.iid(), &query::NAME_CONTAINS_1)
    })
}

fn start_of_main(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BLOCKER_PICK)? {
        return Ok(Outcome::then_sequence(
            vec![Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::Blocker,
                duration: Duration::UntilNextTurn,
            }],
            |ctx, _| draw_with_matt(ctx),
        ));
    }
    draw_with_matt(ctx)
}

fn draw_with_matt(ctx: &Ctx) -> RunResult {
    Ok(if has_matt_ishida(ctx) {
        Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }])
    } else {
        Outcome::Nothing
    })
}

fn inherited_attack_draw(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Attacking { iid, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *iid != me {
        return Ok(Outcome::Nothing); // self-trigger: only when the carrier attacks
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-020",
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
        // [Special Digivolution Condition] [Digivolve] [Tsunomon]: Cost 0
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
                "[When Attacking] [Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【アタック時】［ターンに1回］≪1ドロー≫（自分のデッキからカードを1枚引く）",
                "【攻擊時】［每回合1次］《1抽》（從我方的卡組中抽取1張卡片）",
                "【攻击时】[每回合1次]《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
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
                "[Start of Your Main Phase] 1 of your Digimon gains ＜Blocker＞ until the end of your opponent's turn. Then, if you have a Tamer with [Matt Ishida] in its name, ＜Draw 1＞.",
                "【自分のメインフェイズ開始時】相手のターン終了まで、自分のデジモン1体は≪ブロッカー≫を得る。その後、名称に「石田ヤマト」を含む自分のテイマーがいるなら、≪1ドロー≫。",
                "【我方主要階段開始時】在對方回合結束前，我方1隻數碼寶貝獲得《格擋》。之後，若場上存在我方名稱包含「石田大和」的馴獸師，《1抽》。",
                "【我方的主要阶段开始时】直到对方的回合结束为止，我方的1只数码宝贝获得《阻挡者》效果。此后，若我方场上存在名称中包含“石田大和”的驯兽师，则《抽1张卡》。",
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
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_attack_draw(ctx),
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
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Tsunomon special digivolve line is registered (cost 0).
    #[test]
    fn special_digivolve_from_tsunomon() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ツノモン") && r.cost == 0)
        );
    }

    // [Start of Your Main Phase]: grant ＜Blocker＞ to a Digimon; with a [Matt Ishida] Tamer → also draw 1.
    #[test]
    fn start_of_main_grants_blocker_and_draws_with_matt() {
        let reg = Registry::new(vec![&CARD, &MATT, &MINE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing to Main fires [Start of Your Main Phase]
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-020"])); // Gabumon
        g.players[0].battle.push(inst(2, &["T-MATT"])); // Matt Ishida Tamer
        g.players[0].deck = vec!["T-OPP".into()];
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "Gabumon gained ＜Blocker＞"
        );
        assert_eq!(
            c.players[0].hand.len(),
            before_hand + 1,
            "drew 1 (Matt Ishida present)"
        );
    }

    // Without a [Matt Ishida] Tamer: grant ＜Blocker＞ but no draw.
    #[test]
    fn no_draw_without_matt() {
        let reg = Registry::new(vec![&CARD, &MINE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-020"]));
        g.players[0].deck = vec!["T-OPP".into()];
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "still grants ＜Blocker＞"
        );
        assert_eq!(
            c.players[0].hand.len(),
            before_hand,
            "no draw without Matt Ishida"
        );
    }

    // inherited [When Attacking][OPT] ＜Draw 1＞.
    #[test]
    fn inherited_draws_on_attack() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT15-020", "T-CAR"])); // Gabumon buried
        g.players[0].deck = vec!["T-OPP".into(); 3];
        g.players[1].security = vec![SecCard::down("T-OPP".into())];
        let before_hand = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            before_hand + 1,
            "inherited ＜Draw 1＞ on attack"
        );
    }
}
