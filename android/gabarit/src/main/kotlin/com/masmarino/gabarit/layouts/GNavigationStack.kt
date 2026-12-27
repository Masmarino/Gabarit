package com.masmarino.gabarit

import androidx.activity.compose.PredictiveBackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.SeekableTransitionState
import androidx.compose.animation.core.rememberTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import kotlin.coroutines.cancellation.CancellationException

private val curve = CubicBezierEasing(0.2f, 0.9f, 0.3f, 1f)
private const val DURATION = 420

/** Pages one on the other: each slides in over the last, and the back gesture follows the finger. `content` gets the top one, null: the root. */
@Composable
fun <T> GNavigationStack(stack: List<T>, onBack: () -> Unit, content: @Composable (T?) -> Unit) {
    val state = remember { SeekableTransitionState(stack) }
    val transition = rememberTransition(state, label = "stack")
    LaunchedEffect(stack) { if (state.currentState != stack || state.targetState != stack) state.animateTo(stack) }
    PredictiveBackHandler(enabled = stack.isNotEmpty()) { progress ->
        val target = stack.dropLast(1)
        try {
            progress.collect { state.seekTo(it.progress, target) }
            onBack()
        } catch (cancelled: CancellationException) {
            state.animateTo(stack)
            throw cancelled
        }
    }
    transition.AnimatedContent(
        transitionSpec = {
            if (targetState.size >= initialState.size) {
                (slideInHorizontally(tween(DURATION, easing = curve)) { it } togetherWith slideOutHorizontally(tween(DURATION, easing = curve)) { -it / 3 })
                    .apply { targetContentZIndex = 1f }
            } else {
                (slideInHorizontally(tween(DURATION, easing = curve)) { -it / 3 } togetherWith slideOutHorizontally(tween(DURATION, easing = curve)) { it })
                    .apply { targetContentZIndex = -1f }
            }
        },
        contentKey = { it.size to it.lastOrNull() },
    ) { shown ->
        GTitledPage(Modifier.fillMaxSize().gPageGround()) { content(shown.lastOrNull()) }
    }
}
