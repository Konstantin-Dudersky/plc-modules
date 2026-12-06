# -*- coding: utf-8 -*-
import numpy as np


# Максимальный ток
I = 10;

# Константа
V_ref = 3;

# Предполагаемое значение шунта
R_sense = 0.005;

# Коэффициент усиления
CSA_gain = b = np.array([5, 10, 20, 40]);

# Должно быть в диапазоне 0,25 .. 3 В
Vso = CSA_gain * R_sense * I + V_ref / 2;
print(Vso)

# Для резистора 2512 - максимум 1 Вт
P = I * I * R_sense;
print("P = ", P);
