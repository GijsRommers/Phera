<?php
try {
    return divide(0);
} catch (Error $error) {
    return $error;
}
