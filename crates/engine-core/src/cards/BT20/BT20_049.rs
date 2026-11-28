//! BT20-049 Blimpmon（ブリンプモン） — Digimon / Black / Lv.4 / DP 4000 / play cost 4 / Champion / Data /
//!   [Machine].
//! Digivolve: Black Lv.3: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon can't attack players until the end of
//!     their turn.
//! [Inherited]
//!   ＜Reboot＞ (This Digimon also unsuspends in your opponent's unsuspend phase.)
//! [Security] (none)
//! Q&A: (no official Q&A).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_049::CANT_ATTACK_PROMPT;

/// `[On Play]`/`[When Digivolving]`: 1 opponent Digimon can't attack players until their turn ends.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &CANT_ATTACK_PROMPT)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Restrict {
            iid,
            restriction: Restriction::AttackPlayers,
            duration: until_their_turn_end(ctx),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT20-049",
    name: "ブリンプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] 1 of your opponent's Digimon can't attack players until the end of their turn.",
            "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体はプレイヤーにアタックできない。",
            "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝無法攻擊玩家。",
            "【登场时】【进化时】直到对方的回合结束为止，对方的1只数码宝贝无法攻击玩家。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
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

    // [When Digivolving]: 1 opponent Digimon gains AttackPlayers restriction until their turn ends.
    #[test]
    fn digivolving_locks_opponent_from_attacking_players() {
        let reg = Registry::new(vec![&CARD, &SRC3, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC3"])); // the source to digivolve onto
        g.players[0].hand = vec!["BT20-049".into()];
        g.players[0].deck = vec!["T-SRC3".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-FOE"])); // the opponent target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::AttackPlayers)),
            "the opponent Digimon can't attack players"
        );
    }

    // box0 [On Play] (same body as box1): 1 opponent Digimon gains AttackPlayers restriction until
    // their turn ends, via a real play.
    #[test]
    fn on_play_locks_opponent_from_attacking_players() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT20-049".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::AttackPlayers)),
            "the opponent Digimon can't attack players"
        );
    }

    // inherited ＜Reboot＞: the carrier gains the keyword when Blimpmon is a digivolution card.
    #[test]
    fn inherited_grants_reboot() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-049", "T-FOE"])); // Blimpmon buried
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "inherited ＜Reboot＞ granted to the carrier"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
