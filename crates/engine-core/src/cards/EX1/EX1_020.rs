//! EX1-020 Plesiomon（プレシオモン） — Blue Digimon, Lv.6, DP 11000, play cost 11, Mega, [Plesiosaur], Data.
//! Digivolve: Blue Lv.5: Cost 3.
//! Effect: [Your Turn][Once Per Turn] When one of your opponent's digivolution cards is trashed,
//!         ＜Draw 2＞. (Draw 2 cards from your deck.)
//!         [Your Turn] This Digimon can also attack your opponent's unsuspended Digimon with no
//!         digivolution cards.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

// [Your Turn][OPT] When one of your OPPONENT's digivolution cards is trashed, ＜Draw 2＞.
fn opponent_digivolution_trashed_draw2(ctx: &Ctx) -> RunResult {
    let Event::DigivolutionCardTrashed { ref hosts } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    if !hosts
        .iter()
        .any(|(_, facts)| facts.owner == 1 - ctx.controller)
    {
        return Ok(Outcome::Nothing); // the OPPONENT's digivolution card
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-020",
    name: "プレシオモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::PLESIOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When one of your opponent's digivolution cards is trashed, ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【自分のターン】［ターンに1回］相手のデジモンの進化元が破棄されたとき、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
            "【我方回合】［每回合1次］對方數碼寶貝的進化元遭到廢除時，《2抽》（從我方的卡組中抽取2張卡片）。",
            "【我方的回合】[每回合1次]当对方数码宝贝的进化源被丢弃时，《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::DigivolutionCardTrashed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| opponent_digivolution_trashed_draw2(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::AttackUnsuspended(
                AttackUnsuspendedScope::NoDigivolutionCards,
            )],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Topfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A no-color Option that returns 1 of the opponent's Digimon to hand (trashes its under-card).
    fn bounce(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::TrashBottomDigivolution {
                iid: ctx.game.test_reference(t),
                count: Declared::Fixed(1),
            },
        ]))
    }
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncer",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| bounce(ctx),
        })],
        ..CardDef::EMPTY
    };
    // An unsuspended opponent Digimon with NO digivolution cards (the permission's target).
    static FOE_BARE: CardDef = CardDef {
        number: "T-FB",
        name: "Barefoe",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // effect[0]: on p0's turn, p0 directly trashes p1's bottom digivolution card → Plesiomon
    // draws 2.
    #[test]
    fn draws_two_when_opponent_digivolution_card_trashed() {
        let reg = Registry::new(vec![&CARD, &TOP5, &UNDER, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX1-020"], false));
        g.players[0].hand = vec!["T-BNC".into()];
        g.players[0].deck = vec!["T-TOP5".into(), "T-TOP5".into(), "T-TOP5".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-UNDER", "T-TOP5"], false)); // has a digivolution card
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            deck_before - 2,
            "＜Draw 2＞ from the reactor"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-UNDER"),
            "the digivolution card was trashed"
        );
    }

    // effect[0] negative: it must be the OPPONENT's digivolution card — YOUR OWN card trashing does
    // not fire the reactor.
    #[test]
    fn does_not_draw_for_own_digivolution_card_trash() {
        // A self-bouncing Option so the trashed under-card is p0's OWN.
        fn self_bounce(ctx: &Ctx) -> RunResult {
            let Some(t) = ctx.pick_digimon(crate::FilterData::your_digimon(), false)? else {
                return Ok(crate::OutcomeData::Nothing);
            };
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::TrashBottomDigivolution {
                    iid: ctx.game.test_reference(t),
                    count: Declared::Fixed(1),
                },
            ]))
        }
        static SELF_BOUNCER: CardDef = CardDef {
            number: "T-SBN",
            name: "SelfBouncer",
            card_type: CardType::Option,
            colors: &[],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| self_bounce(ctx),
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP5, &UNDER, &SELF_BOUNCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 20;
        // Plesiomon (iid 1) is the top; a second p0 Digimon (iid 2) with an under-card gets bounced.
        g.players[0].battle.push(inst(1, &["EX1-020"], false));
        g.players[0]
            .battle
            .push(inst(2, &["T-UNDER", "T-TOP5"], false));
        g.players[0].hand = vec!["T-SBN".into()];
        g.players[0].deck = vec!["T-TOP5".into(), "T-TOP5".into()];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            deck_before,
            "own digivolution card trash ⇒ no draw"
        );
    }

    // persistent: on the controller's own turn, Plesiomon may attack an unsuspended opponent with no
    // digivolution cards (a legal target only via the permission); NOT one that has an under-card.
    #[test]
    fn may_attack_unsuspended_no_digivolution_opponent() {
        let reg = Registry::new(vec![&CARD, &FOE_BARE, &UNDER, &TOP5]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 20;
        let mut me = inst(1, &["EX1-020"], false);
        me.entered_turn = 0; // not summoning-sick
        g.players[0].battle.push(me);
        g.players[1].battle.push(inst(10, &["T-FB"], false)); // unsuspended, no digivolution cards
        g.players[1]
            .battle
            .push(inst(11, &["T-UNDER", "T-FB"], false)); // unsuspended, HAS one
        let acts = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            acts.contains(&Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10)
            }),
            "may attack the unsuspended no-digivolution-card opponent"
        );
        assert!(
            !acts.contains(&Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(11)
            }),
            "may NOT attack the unsuspended opponent that HAS digivolution cards"
        );
    }
}
