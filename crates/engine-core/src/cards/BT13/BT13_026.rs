//! BT13-026 TeslaJellymon（テスラジェリーモン） — Digimon / Blue / Lv.4 / DP 5000 / play 5 / digivolve Blue 2 from Lv.3
//! Traits: Mollusk · Form Champion · Attribute Data
//! [Effect] [When Attacking] ＜Draw 1＞ (Draw 1 card from your deck.)
//! [Inherited] [When Attacking] Trash the bottom digivolution card of 1 of your opponent's Digimon.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_026::TRASH_PICK;

/// [When Attacking] ＜Draw 1＞.
fn attacking_draw_one(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

/// [Inherited][When Attacking] trash the bottom digivolution card of 1 opponent Digimon.
fn inherited_attacking_trash_bottom(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    match ctx.pick_from_iids_prompt(cands, 1, 1, &TRASH_PICK)?.first() {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
            iid: iid.clone(),
            count: Declared::Fixed(1),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT13-026",
    name: "テスラジェリーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] ＜Draw 1＞ (Draw 1 card from your deck.)",
                "【アタック時】≪1ドロー≫（自分のデッキからカードを1枚引く）",
                "【攻擊時】《1抽》（從我方的卡組中抽取1張卡片）",
                "【攻击时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Trash the bottom digivolution card of 1 of your opponent's Digimon.",
                "【アタック時】相手のデジモン1体の進化元を、下から1枚破棄する。",
                "【攻擊時】從最下面廢除對方1隻數碼寶貝的進化元卡1張。",
                "【攻击时】丢弃对方1只数码宝贝最下方的1张进化源。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| attacking_draw_one(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_attacking_trash_bottom(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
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
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DECK: CardDef = CardDef {
        number: "T-D",
        name: "Deckmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking] (own top): ＜Draw 1＞.
    #[test]
    fn attacking_draws_one() {
        let reg = Registry::new(vec![&CARD, &DECK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-026"]));
        g.players[0].deck = vec!["T-D".into(); 5];
        let h0 = g.players[0].hand.len();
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
            h0 + 1,
            "drew 1 when attacking"
        );
    }

    // [Inherited][When Attacking]: trash the bottom digivolution card of 1 opp Digimon.
    #[test]
    fn inherited_attacking_trashes_bottom_dv_card() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP, &UNDER, &DECK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-026", "T-CAR"])); // TeslaJellymon under a carrier
        g.players[0].deck = vec!["T-D".into(); 5];
        g.players[1].battle.push(inst(10, &["T-UND", "T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .cloned()
            .unwrap();
        assert_eq!(
            opp.stack(),
            vec!["T-OPP".to_string()],
            "bottom dv-card trashed"
        );
    }
}
