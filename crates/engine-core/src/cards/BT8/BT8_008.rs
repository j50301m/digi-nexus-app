//! BT8-008 Gammamon（ガンマモン） — digimon / red / Lv.3 / DP 2000 / play 3 / Rookie / Virus / [Ceratopsian].
//! Digivolve: colors red; cost 0; level 2.
//! Effect: 【自分のターン】[ターンに1回]赤の自分のテイマーが登場したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。
//! Inherited: 【アタック時】このデジモンがDP6000以上のとき、DP3000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_008::DELETE_PROMPT;

fn on_red_tamer_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        let &CardPlayFacts {
            player, ref iid, ..
        } = play.receipt();
        // "[Your Turn] when YOU play a red Tamer".
        if player != ctx.controller || ctx.game.turn() != ctx.controller {
            return false;
        }
        let is_red =
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| d.has_color(Color::Red));
        if !is_red {
            return false;
        }
        true
    })
}

fn on_red_tamer_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

fn inherited_when_attacking_delete(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If THIS Digimon (the carrier) has 6000 DP or more" — read the attacker's effective DP.
    if ctx.dp(&me) < 6000 {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PROMPT,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-008",
    name: "ガンマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::CERATOPSIAN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play a red Tamer, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "【自分のターン】[ターンに1回]赤の自分のテイマーが登場したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "【我方回合】［每回合1次］我方紅色馴獸師登場時，《1抽》（從我方的卡組中抽取1張卡片）。",
                "【我方的回合】[每回合1次]当我方的红色驯兽师登场时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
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
                "[When Attacking] If this Digimon has 6000 DP or more, delete 1 of your opponent's Digimon with 3000 DP or less.",
                "【アタック時】このデジモンがDP6000以上のとき、DP3000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】此數碼寶貝的DP值6000以上時，消滅對方1隻DP值3000以下的數碼寶貝。",
                "【攻击时】当此数码宝贝的DP为6000或更高时，消灭对方1只DP不高于3000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(on_red_tamer_played_trigger)),
                run: |ctx| on_red_tamer_played(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A 6000-DP carrier top — buries Gammamon so the inherited [When Attacking] meets its ≥6000 gate.
    static CARRIER6000: CardDef = CardDef {
        number: "T-C6",
        name: "Carrier6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A 5000-DP carrier — below the ≥6000 gate, so the inherited box does nothing.
    static CARRIER5000: CardDef = CardDef {
        number: "T-C5",
        name: "Carrier5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000), // ≤ 3000 → deletable
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10; // deep on p0 so a Tamer play never flips the turn mid-action
        g.next_iid = 50;
        g
    }

    // effect[0]: playing a RED Tamer on your turn draws 1 (isolated via a no-Gammamon control).
    #[test]
    fn red_tamer_play_draws_one() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &FILLER]);
        let mut g = base_game();
        g.next_iid = 10; // past the pre-placed Gammamon
        g.players[0].battle.push(inst(1, &["BT8-008"]));
        g.players[0].hand = vec!["T-RT".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // the ＜Draw 1＞ source
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let with_g = e.committed().players[0].hand.len();

        // Control: same play, no Gammamon → no draw.
        let reg2 = Registry::new(vec![&CARD, &RED_TAMER, &FILLER]);
        let mut g2 = base_game();
        g2.players[0].hand = vec!["T-RT".into()];
        g2.players[0].deck = vec!["T-FILL".into()];
        let mut e2 = Engine::new(g2, &reg2);
        assert_eq!(
            e2.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let without_g = e2.committed().players[0].hand.len();
        assert_eq!(
            with_g,
            without_g + 1,
            "Gammamon drew exactly 1 on the red-Tamer play"
        );
    }

    // effect[0]: a BLUE Tamer is not red → no draw.
    #[test]
    fn blue_tamer_play_does_not_draw() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &FILLER]);
        let mut g = base_game();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT8-008"]));
        g.players[0].hand = vec!["T-BT".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let with_g = e.committed().players[0].hand.len();

        let reg2 = Registry::new(vec![&CARD, &BLUE_TAMER, &FILLER]);
        let mut g2 = base_game();
        g2.players[0].hand = vec!["T-BT".into()];
        g2.players[0].deck = vec!["T-FILL".into()];
        let mut e2 = Engine::new(g2, &reg2);
        assert_eq!(
            e2.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            with_g,
            e2.committed().players[0].hand.len(),
            "a blue Tamer draws nothing"
        );
    }

    // An aura that makes every friendly card ALSO red on the board (§2-2, the Q1728
    // "gained colour" — a current fact the print cannot see).
    static RED_AURA: CardDef = CardDef {
        number: "T-AURA-R",
        name: "Red Aura",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(0),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddColor(Color::Red)]),
        }],
        ..CardDef::EMPTY
    };

    // Regression: "when you play a red Tamer" is judged by the played Tamer's CURRENT
    // colour. A printed-blue Tamer the board makes red IS a red Tamer — the draw fires. (The
    // printed read answered "blue" and drew nothing.)
    #[test]
    fn playing_a_tamer_that_is_red_only_by_board_effect_draws_one() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER, &FILLER, &RED_AURA]);
        let mut g = base_game();
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT8-008"]));
        g.players[0].battle.push(inst(2, &["T-AURA-R"]));
        g.players[0].hand = vec!["T-BT".into()]; // printed BLUE
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(
            c.players[0].deck.is_empty() && c.players[0].hand.len() == 1,
            "the played Tamer is red NOW, so Gammamon drew the deck's one card"
        );
    }

    // inherited [When Attacking]: carrier (6000) over Gammamon attacks the player → deletes a ≤3000 foe.
    #[test]
    fn inherited_deletes_when_carrier_at_6000() {
        let reg = Registry::new(vec![&CARD, &CARRIER6000, &WEAK]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT8-008", "T-C6"])); // carrier 6000 over Gammamon
        g.players[1].battle.push(inst(10, &["T-WEAK"])); // 3000 → deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "deleted at ≥6000 DP"
        );
    }

    // inherited [When Attacking]: carrier at 5000 (< 6000) → the inherited box does nothing.
    #[test]
    fn inherited_does_nothing_below_6000() {
        let reg = Registry::new(vec![&CARD, &CARRIER5000, &WEAK]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT8-008", "T-C5"])); // carrier 5000
        g.players[1].battle.push(inst(10, &["T-WEAK"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::Idle, "below 6000 → no delete pick");
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the foe survived"
        );
    }
}
